#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

#[macro_use]
mod console;
mod config;
mod lang_items;
mod loader;
mod sbi;
mod syscall;
mod task;
mod trap;
mod timer;
mod mm;
mod sync;

extern crate alloc;

use core::arch::global_asm;


global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }
    let sbss_ptr = sbss as *const () as usize;
    let ebss_ptr = ebss as *const () as usize;
    (sbss_ptr..ebss_ptr).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}


#[no_mangle]
pub fn rust_main() -> ! {
    clear_bss();
    mm::init();
    println!("[Kernel] Hello, world!");
    trap::init();
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    loader::load_apps();
    task::run_first_task();
    panic!("Unreachable in rust_main!");
}


#[macro_use]
extern crate bitflags;
