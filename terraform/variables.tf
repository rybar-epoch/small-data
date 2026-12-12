variable "project_id" {
  description = "Google Cloud project to deploy into. Billing must be enabled, even to stay within the free tier."
  type        = string
}

variable "region" {
  description = "Region for the VM, its IP address and the image registry. The e2-micro free tier covers only these three."
  type        = string
  default     = "us-central1"

  validation {
    condition     = contains(["us-west1", "us-central1", "us-east1"], var.region)
    error_message = "The e2-micro free tier covers only us-west1, us-central1 and us-east1."
  }
}

variable "zone" {
  description = "Zone for the VM, inside var.region."
  type        = string
  default     = "us-central1-a"
}

variable "domain" {
  description = <<-EOT
    Hostname the app is served at. Point its DNS A record at the `ip_address`
    output. Leave empty to use <ip>.sslip.io, which resolves to the VM's IP
    with no DNS setup.
  EOT
  type        = string
  default     = ""
}

variable "image_tag" {
  description = "Tag of the small-data image in Artifact Registry that the VM runs."
  type        = string
  default     = "latest"
}

variable "ssh_source_ranges" {
  description = "Addresses allowed to SSH to the VM. The default is Identity-Aware Proxy's range, for `gcloud compute ssh --tunnel-through-iap`."
  type        = list(string)
  default     = ["35.235.240.0/20"]
}
