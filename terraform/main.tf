# One free-tier e2-micro VM running three containers on the host network:
#
#   Caddy      :80, :443  real certificate from Let's Encrypt, HTTP/2 and
#                         HTTP/3 to browsers, proxies to the app over HTTPS
#   small-data 127.0.0.1:3000
#   PostgreSQL 127.0.0.1:5432
#
# Postgres data and Caddy's certificates live on a separate persistent disk,
# so the VM itself is disposable: changing its configuration replaces it.
#
# Only Caddy is reachable from outside. The app keeps all live-update state in
# one process (see AppState), so it must run as a single instance anyway.

locals {
  services = [
    "artifactregistry.googleapis.com",
    "compute.googleapis.com",
    "iap.googleapis.com",
  ]

  image  = "${var.region}-docker.pkg.dev/${var.project_id}/${google_artifact_registry_repository.small_data.repository_id}/small-data:${var.image_tag}"
  domain = var.domain != "" ? var.domain : "${replace(google_compute_address.small_data.address, ".", "-")}.sslip.io"
}

resource "google_project_service" "services" {
  for_each = toset(local.services)

  service            = each.value
  disable_on_destroy = false
}

# --- Container images -------------------------------------------------------

resource "google_artifact_registry_repository" "small_data" {
  repository_id = "small-data"
  location      = var.region
  format        = "DOCKER"
  description   = "small-data server images"

  # The free tier includes 0.5 GB of storage: keep only the last few images.
  cleanup_policy_dry_run = false
  cleanup_policies {
    id     = "keep-recent"
    action = "KEEP"
    most_recent_versions {
      keep_count = 3
    }
  }
  cleanup_policies {
    id     = "delete-older"
    action = "DELETE"
    condition {
      tag_state  = "ANY"
      older_than = "86400s"
    }
  }

  depends_on = [google_project_service.services]
}

# --- Identity ---------------------------------------------------------------

resource "google_service_account" "vm" {
  account_id   = "small-data-vm"
  display_name = "small-data VM"

  depends_on = [google_project_service.services]
}

resource "google_artifact_registry_repository_iam_member" "vm_pulls_images" {
  repository = google_artifact_registry_repository.small_data.name
  location   = google_artifact_registry_repository.small_data.location
  role       = "roles/artifactregistry.reader"
  member     = "serviceAccount:${google_service_account.vm.email}"
}

resource "google_project_iam_member" "vm_writes_logs" {
  for_each = toset(["roles/logging.logWriter", "roles/monitoring.metricWriter"])

  project = var.project_id
  role    = each.value
  member  = "serviceAccount:${google_service_account.vm.email}"
}

# --- Network ----------------------------------------------------------------

resource "google_compute_network" "small_data" {
  name                    = "small-data"
  auto_create_subnetworks = false

  depends_on = [google_project_service.services]
}

resource "google_compute_subnetwork" "small_data" {
  name          = "small-data"
  network       = google_compute_network.small_data.id
  region        = var.region
  ip_cidr_range = "10.10.0.0/24"
}

# Static, so the DNS name stays valid across VM recreation.
resource "google_compute_address" "small_data" {
  name   = "small-data"
  region = var.region

  depends_on = [google_project_service.services]
}

resource "google_compute_firewall" "web" {
  name    = "small-data-web"
  network = google_compute_network.small_data.id

  # 80 for Let's Encrypt's HTTP challenge and the redirect to HTTPS; UDP 443
  # for HTTP/3.
  allow {
    protocol = "tcp"
    ports    = ["80", "443"]
  }
  allow {
    protocol = "udp"
    ports    = ["443"]
  }
  source_ranges = ["0.0.0.0/0"]
  target_tags   = ["small-data"]
}

resource "google_compute_firewall" "ssh" {
  name    = "small-data-ssh"
  network = google_compute_network.small_data.id

  allow {
    protocol = "tcp"
    ports    = ["22"]
  }
  source_ranges = var.ssh_source_ranges
  target_tags   = ["small-data"]
}

# --- VM ---------------------------------------------------------------------

# Postgres listens only on localhost, so this mostly guards against other
# processes on the VM. It is kept in Terraform state: keep state private.
resource "random_password" "postgres" {
  length  = 32
  special = false # used in DATABASE_URL unescaped
}

# The free tier covers 30 GB of standard persistent disk in all: 10 here and
# 10 for the boot disk.
resource "google_compute_disk" "data" {
  name = "small-data-data"
  type = "pd-standard"
  zone = var.zone
  size = 10

  # Holds the database. Remove this line deliberately to delete it.
  lifecycle {
    prevent_destroy = true
  }

  depends_on = [google_project_service.services]
}

# The VM's boot configuration. GCE applies a metadata change in place, but
# cloud-init has already run, so replace the VM instead: it keeps no state of
# its own.
resource "terraform_data" "user_data" {
  input = templatefile("${path.module}/cloud-init.yaml.tftpl", {
    image             = local.image
    registry          = "${var.region}-docker.pkg.dev"
    domain            = local.domain
    postgres_password = random_password.postgres.result
  })
}

resource "google_compute_instance" "small_data" {
  name         = "small-data"
  machine_type = "e2-micro" # the free-tier machine type
  zone         = var.zone
  tags         = ["small-data"]

  boot_disk {
    initialize_params {
      # Container-Optimized OS: Docker preinstalled, updates itself.
      image = "cos-cloud/cos-stable"
      # The free tier covers 30 GB of *standard* persistent disk; the default
      # type, pd-balanced, is billed.
      type = "pd-standard"
      size = 10
    }
  }

  attached_disk {
    source      = google_compute_disk.data.id
    device_name = "data" # appears as /dev/disk/by-id/google-data
  }

  network_interface {
    subnetwork = google_compute_subnetwork.small_data.id
    access_config {
      nat_ip = google_compute_address.small_data.address
    }
  }

  service_account {
    email  = google_service_account.vm.email
    scopes = ["cloud-platform"]
  }

  shielded_instance_config {
    enable_secure_boot = true
  }

  metadata = {
    google-logging-enabled = "true"
    user-data              = terraform_data.user_data.output
  }

  # Replaced, not created first: the data disk can attach to only one VM, and
  # the free tier covers only one e2-micro.
  lifecycle {
    replace_triggered_by = [terraform_data.user_data]
  }

  depends_on = [
    google_artifact_registry_repository_iam_member.vm_pulls_images,
    google_project_iam_member.vm_writes_logs,
  ]
}
