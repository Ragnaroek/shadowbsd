#![no_std]
#![no_main]

mod hostif;

use kernel;

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn _start() {
    kernel::boot();
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    /* todo: write to the console, then trap */
    loop {}
}
