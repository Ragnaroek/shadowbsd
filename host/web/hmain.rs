#![no_std]
#![no_main]
pub mod consoles;
pub mod hostif;

use kernel;

use crate::hostif::__host_cons_write;

#[unsafe(no_mangle)]
pub extern "C" fn hmain() {
    consoles::setup();

    //setup_web_host(consoles);
    //__host_cons_write("ShadowBSD host setup done");
    kernel::boot();
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    /* todo: write to the console, then trap */
    loop {}
}
