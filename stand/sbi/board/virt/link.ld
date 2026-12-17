OUTPUT_ARCH(riscv)
ENTRY(_start)

SECTIONS {
    . = 0x81200000;
    .text   : { KEEP(*(.text.entry)) *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) *(.srodata .srodata.*) }
    .data   : { *(.data .data.*) *(.sdata .sdata.*) }
    . = ALIGN(8);
    .bss    : {
        __bss_start = .;
        *(.bss .bss.*) *(.sbss .sbss.*)
        . = ALIGN(8);
        __bss_end = .;
    }
    . = ALIGN(16);
    . += 64K;
    __stack_top = .;
}
