#![no_std]

pub const HOSTIF_ABI_VERSION: u32 = 1;

pub trait HostIf {
    // versioning
    fn abi_version() -> u32;

    // console
    fn cons_write(buf: &[u8]) -> usize;
    fn cons_read(buf: &mut [u8]) -> usize;
}
