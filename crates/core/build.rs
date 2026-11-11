//! Puts `migrations/` into the binary, in number order.

fn main() {
    freeorbit_build_lists::write_migrations("migrations");
}
