#![no_std]
#![no_main]
pub mod hostif;

use kernel;

#[unsafe(no_mangle)]
pub extern "C" fn hmain() {
    kernel::boot();
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    /* todo: write to the console, then trap */
    loop {}
}
