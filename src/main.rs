#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(learn_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use learn_os::println;
use bootloader::{BootInfo, entry_point};
use x86_64::structures::paging::PageTable;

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

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    // this function is the entry point, since the linker looks for a function
    // named `_start` by default
    use learn_os::memory;
    use x86_64::{structures::paging::Translate, VirtAddr};
    use x86_64::structures::paging::Page;

    println!("Hello World{}", "!");
    learn_os::init();

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe { memory::BootInfoFrameAllocator::init(&boot_info.memory_map) };

    let page = Page::containing_address(VirtAddr::new(0xdeadbeef000));
    memory::create_example_mapping(page, &mut mapper, &mut frame_allocator);

    let page_ptr: *mut u64 = page.start_address().as_mut_ptr();
    unsafe { page_ptr.offset(400).write_volatile(0x_f021_f077_f065_f04e) };


    #[cfg(test)]
    test_main();

    println!("It did not crash!");
    learn_os::hlt_loop();
}