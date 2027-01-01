#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![reexport_test_harness_main = "test_main"]
#![test_runner(aerugo_os::test_runner)]

use core::panic::PanicInfo;
use aerugo_os::println;


/*
 * entrypoint
 */

#[unsafe(no_mangle)] // don't mangle the name of this function
pub extern "C" fn _start() -> ! {
    test_main();

    loop {}
}

fn test_runner(_tests: &[&dyn Fn()]) {
    unimplemented!();
}


#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    aerugo_os::test_panic_handler(info)
}


/*
 * test cases to run just after boot
 */

#[test_case]
fn test_println() {
    println!("test_println output");
}