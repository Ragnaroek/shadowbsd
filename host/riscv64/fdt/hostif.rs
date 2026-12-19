use arch;
use common::console::Console;

type Cons = arch::console::SbiCons;

#[unsafe(no_mangle)]
pub fn __host_cons_write(buf: &[u8]) -> usize {
    Cons::write(buf)
}

#[unsafe(no_mangle)]
pub fn __host_cons_read(buf: &mut [u8]) -> usize {
    Cons::read(buf)
}
