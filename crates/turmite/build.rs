//! The migrations are part of the binary. Without this, a new file alone does not start a new build.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
