#![no_std]

pub trait Platform {
    //fn cons_write(buf: &[u8]);
    //fn image() -> &'static [u8];
    fn enter() -> !;
}

pub fn lmain<P: Platform>() -> ! {
    P::enter()
}
