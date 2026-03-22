#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(learn_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use core::panic::PanicInfo;
use learn_os::println;
use bootloader::{BootInfo, entry_point};
use x86_64::structures::paging::PageTable;
use alloc::{boxed::Box, vec, vec::Vec, rc::Rc};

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
    use x86_64::{structures::paging::Translate, VirtAddr};
    use x86_64::structures::paging::Page;
    use learn_os::allocator;
    use learn_os::memory::{self, BootInfoFrameAllocator};

    println!("Hello World{}", "!");
    learn_os::init();

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe { BootInfoFrameAllocator::init(&boot_info.memory_map) };

    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("init_heap failed");

    let heap_value = Box::new(42);
    println!("heap_value at {:p}", heap_value);

    let mut vec = alloc::vec::Vec::new();
    for i in 0..100 {
        vec.push(i);
    }
    println!("vec at {:p}", vec.as_slice());

    let reference_counted = Rc::new(vec![1,2,3]);
    let reference_counted_two = reference_counted.clone();

    println!("current reference counted is {} times", Rc::strong_count(&reference_counted_two));
    core::mem::drop(reference_counted);
    println!("current reference counted is now {} times", Rc::strong_count(&reference_counted_two));
    


    #[cfg(test)]
    test_main();

    println!("It did not crash!");
    learn_os::hlt_loop();
}