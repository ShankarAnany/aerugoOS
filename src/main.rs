#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(aerugo_os::test_runner)] // use test_runner from lib.rs
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use aerugo_os::println;


/* no_mangle makes sure compiler doesnt change the name
 * extern "C" tells compiler to use C calling convention
 */

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    #[cfg(test)]
    test_main();

    loop {}
}


/*
 * panic handlers for main.rs
 */

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);

    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    aerugo_os::test_panic_handler(info)
}