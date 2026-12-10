#![no_main]

use common::Platform;

struct Bcm2835 {}

#[unsafe(no_mangle)]
pub extern "C" fn lstart() -> ! {
    common::lmain::<Bcm2835>()
}
