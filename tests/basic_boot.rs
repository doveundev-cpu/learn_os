#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(learn_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use learn_os::println;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    learn_os::test_panic_handler(_info);
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    test_main();
    loop {}
}

fn test_runner(tests: &[&dyn learn_os::Testable]) {
    learn_os::test_runner(tests);
}

#[test_case]
fn test_println() {
    println!("test_println output");
}

