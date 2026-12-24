/// The migrations are part of the program, so build it again if they change.
fn main() {
    println!("cargo:rerun-if-changed=../../migrations");
}
