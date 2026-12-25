// disables standard library and rust-level entrypoints
#![no_std]
#![no_main]

use core::panic::PanicInfo;

// this function is called when panicking
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// no_mangle makes sure compiler doesnt change the name
// extern "C" tells compiler to use C calling convention
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {}
}