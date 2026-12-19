use common::console::Console;

/// SBI DBCN exists on every RISC-V and is the fallback consoles
/// for all RISC-V based hosts.
pub struct SbiCons;

const EID_DBCN: usize = 0x4442_434E; // "DBCN"
const FID_WRITE: usize = 0;

impl Console for SbiCons {
    fn init() {}
    fn name() -> &'static str {
        "cons:sbi"
    }

    fn write(buf: &[u8]) -> usize {
        let (err, written): (isize, usize);
        unsafe {
            core::arch::asm!("ecall",
                in("a7") EID_DBCN, in("a6") FID_WRITE,
                inlateout("a0") buf.len() => err,
                inlateout("a1") buf.as_ptr() as usize => written, // phys addr, lo (MMU off)
                in("a2") 0usize,                                  // phys addr, hi
            );
        }
        if err != 0 { 0 } else { written }
    }

    fn read(buf: &mut [u8]) -> usize {
        0
    }
}
