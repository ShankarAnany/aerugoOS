// disables standard library and rust-level entrypoints
#![no_std]
#![no_main]

mod vga_buffer;

use core::panic::PanicInfo;

// this function is called when panicking
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);

    loop {}
}

// no_mangle makes sure compiler doesnt change the name
// extern "C" tells compiler to use C calling convention
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    loop {}
}