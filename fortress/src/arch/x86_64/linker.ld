/* Fortress on x86_64: loaded by QEMU or any PVH loader, or by GRUB (Multiboot2), at 1 MiB, identity mapped. */
ENTRY(pvh_start32)

PHDRS
{
    note   PT_NOTE;
    text   PT_LOAD FLAGS(5);   /* R X */
    rodata PT_LOAD FLAGS(4);   /* R   */
    data   PT_LOAD FLAGS(6);   /* R W */
}

SECTIONS
{
    . = 1M;
    __kernel_start = .;

    .multiboot2 : { KEEP(*(.multiboot2)) } :text
    .note.pvh : { KEEP(*(.note.pvh)) } :text :note

    .text : ALIGN(4K) { KEEP(*(.text.boot)) *(.text .text.*) } :text

    .rodata : ALIGN(4K) { __rodata_start = .; *(.rodata .rodata.*) } :rodata

    .data : ALIGN(4K) {
        __data_start = .;
        *(.data .data.*) *(.got .got.*)
        __data_end = .;
    } :data

    .bss : ALIGN(4K) {
        __bss_start = .;
        *(.bss .bss.*) *(COMMON)
        __bss_end = .;
    } :data

    /* The warm restart (kexec, arch/x86_64/warm.rs): a clean copy of .data,
       made by boot.S before kmain runs, and room for the boot information
       Neo hands itself. Not zeroed by boot.S, so the copy outlives .bss. */
    .kexec (NOLOAD) : ALIGN(4K) {
        __kexec_stash = .;
        . += SIZEOF(.data);
        . = ALIGN(4K);
        __kexec_info = .;
        . += 64K;
        __kexec_info_end = .;
    } :data

    . = ALIGN(4K);
    __kernel_end = .;

    /DISCARD/ : { *(.eh_frame*) *(.comment) }
}
