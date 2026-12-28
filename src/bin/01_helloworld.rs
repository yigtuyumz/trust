#![no_implicit_prelude]
extern crate std;

fn main() -> ! {
    ::trust::put_banner();
    ::std::println!("Hello, world!");
    std::eprintln!("This is an error message, and it's printed to the STDERR (fd = 2).");
    std::println!("std::println!() is a macro in rust!");
    std::process::exit(0);
}
