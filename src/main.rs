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
static HELLO: &[u8] = b"Hello World!";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let vga_buffer = 0xb8000 as *mut u8;

    for (i, &byte) in HELLO.iter().enumerate() {
        // unsafe tells rust that we are POSITIVE that the pointers are valid
        unsafe {
            *vga_buffer.offset(i as isize * 2) = byte;
            *vga_buffer.offset(i as isize * 2 + 1) = 0xb;
        }
    }

    loop {}
}