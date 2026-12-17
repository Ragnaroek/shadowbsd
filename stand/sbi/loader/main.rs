#![feature(asm_experimental_arch)]
#![no_main]
#![no_std]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

// OpenSBI enters in S-mode: a0 = hartid, a1 = FDT
global_asm!(
    ".section .text.entry",
    ".globl _start",
    "_start:",
    "    la   sp, __stack_top",
    "    la   t0, __bss_start",
    "    la   t1, __bss_end",
    "1:  bgeu t0, t1, 2f",
    "    sd   zero, 0(t0)",
    "    addi t0, t0, 8",
    "    j    1b",
    "2:  call loader_main",
    "3:  wfi",
    "    j    3b",
);

const SBI_EXT_DBCN: usize = 0x4442_434E; // debug console (SBI 2.0)
const SBI_EXT_LEGACY_PUTCHAR: usize = 0x01; // legacy fallback

fn putc(c: u8) {
    let err: isize;
    unsafe {
        asm!("ecall",
             inlateout("a0") c as usize => err,
             in("a6") 2usize,            // DBCN write_byte
             in("a7") SBI_EXT_DBCN,
             lateout("a1") _);
    }
    if err != 0 {
        // DBCN not available: legacy console_putchar
        unsafe {
            asm!("ecall",
                 inlateout("a0") c as usize => _,
                 in("a7") SBI_EXT_LEGACY_PUTCHAR,
                 lateout("a1") _);
        }
    }
}

fn puts(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            putc(b'\r');
        }
        putc(b);
    }
}

#[unsafe(no_mangle)]
extern "C" fn loader_main(_hartid: usize, _fdt: usize) -> ! {
    puts("\nHello from the ShadowBSD loader!\n");
    loop {
        unsafe { asm!("wfi") };
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    puts("loader panic\n");
    loop {
        unsafe { asm!("wfi") };
    }
}
