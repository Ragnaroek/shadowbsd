#![no_std]
#![no_main]

use crate::host::__host_cons_write;

pub mod host;

pub fn boot() {
    __host_cons_write("Boot ShadowBSD".as_bytes());
}
