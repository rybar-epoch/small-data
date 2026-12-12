output "url" {
  description = "Where the app is served. Let's Encrypt issues the certificate a minute or so after the VM boots."
  value       = "https://${local.domain}"
}

output "ip_address" {
  description = "The VM's static IP. If you set var.domain, point its A record here."
  value       = google_compute_address.small_data.address
}

output "image" {
  description = "Push the server image here; the VM runs it."
  value       = local.image
}

output "ssh" {
  description = "Command to SSH to the VM."
  value       = "gcloud compute ssh ${google_compute_instance.small_data.name} --project ${var.project_id} --zone ${var.zone} --tunnel-through-iap"
}

output "deploy" {
  description = "After pushing a new image, run this to restart the server on it."
  value       = "gcloud compute ssh ${google_compute_instance.small_data.name} --project ${var.project_id} --zone ${var.zone} --tunnel-through-iap --command 'sudo systemctl restart small-data'"
}
