#![no_std]
#![no_main]
pub mod consoles;
pub mod hostif;

use kernel;

#[unsafe(no_mangle)]
pub extern "C" fn hmain() {
    consoles::setup();

    kernel::boot();
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    /* todo: write to the console, then trap */
    loop {}
}
