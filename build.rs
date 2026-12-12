// Migrations are embedded in the binary by `sqlx::migrate!`. Rebuild when they
// change, so a new migration file is picked up without touching any Rust code.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
