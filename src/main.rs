#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod vga_buffer;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("ERROR: {}", info);
    loop {}
}

// static HELLO: &[u8] = b"Hello World! an empty fucking kernel";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World!");
    panic!("some panic");

    /* let vga_buff = 0xb8128 as *mut u8;
    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buff.offset(i as isize * 2) = byte;
            *vga_buff.offset(i as isize * 2 + 1) = 0x0;
        }
    } */
    // reason for leaving those comments are very simple, made the vga_buffer.rs to prevent using
    // many unsafe code... with some additional like println! macro
    //

    loop {}
}
