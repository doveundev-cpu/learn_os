#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(learn_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use learn_os::println;

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("{}", _info);
    learn_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    learn_os::test_panic_handler(_info);
    learn_os::hlt_loop();
}

#[no_mangle] // don't mangle the name of this function
pub extern "C" fn _start() -> ! {
    // this function is the entry point, since the linker looks for a function
    // named `_start` by default
    println!("Hello World{}", "!");
    learn_os::init();

    use x86_64::registers::control::Cr3;

    let (level_4_table, _) = Cr3::read();
    println!("Level 4 table at address: {:?}", level_4_table.start_address());

    #[cfg(test)]
    test_main();

    println!("It did not crash!");
    learn_os::hlt_loop();
}