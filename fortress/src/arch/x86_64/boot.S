/*
 * Fortress x86_64 entry, PVH boot protocol.
 *
 * The loader (QEMU -kernel, or a PVH-capable boot loader) jumps to
 * pvh_start32 in 32-bit protected mode with paging off and %ebx pointing
 * at the hvm_start_info structure. We build identity page tables for the
 * first 1 GiB, switch to long mode and call the Rust entry point.
 *
 * The same entry also serves Multiboot2 loaders (GRUB, on BIOS and UEFI
 * PCs): they enter it the same way, with %eax = 0x36d76289 and %ebx
 * pointing at the Multiboot2 information. kmain gets both and tells them
 * apart.
 */

    /* Multiboot2 header: must lie in the first 32 KiB of the file. */
    .section .multiboot2, "a"
    .p2align 3
mb2_header:
    .long 0xe85250d6                /* magic */
    .long 0                         /* architecture: i386 protected mode */
    .long mb2_header_end - mb2_header
    .long -(0xe85250d6 + (mb2_header_end - mb2_header))
    .short 5, 1                     /* framebuffer request, optional */
    .long 20
    .long 1920, 1080, 32            /* preferred: Full HD, 32 bits. The desk (800 x 600) is drawn in the middle; a loader that cannot do it gives what it has */
    .long 0                         /* pad to 8 bytes */
    .short 0, 0                     /* end tag */
    .long 8
mb2_header_end:

    .section .note.pvh, "a"
    .p2align 2
    .long 4                 /* name size: "Xen\0" */
    .long 4                 /* descriptor size */
    .long 18                /* XEN_ELFNOTE_PHYS32_ENTRY */
    .asciz "Xen"
    .long pvh_start32

    .section .text.boot, "ax"
    .code32
    .global pvh_start32
pvh_start32:
    cli
    cld
    mov %ebx, %edi                  /* keep start_info for kmain (1st arg) */
    mov %eax, %esi                  /* and the loader's magic (2nd arg) */

    /* PML4[0] -> PDPT, PDPT[0] -> PD, PD = 512 x 2 MiB pages = 1 GiB */
    mov $boot_pdpt, %eax
    or  $0x3, %eax
    mov %eax, boot_pml4

    mov $boot_pd, %eax
    or  $0x3, %eax
    mov %eax, boot_pdpt

    xor %ecx, %ecx
1:  mov %ecx, %eax
    shl $21, %eax
    or  $0x83, %eax                 /* present | writable | huge */
    mov %eax, boot_pd(,%ecx,8)
    inc %ecx
    cmp $512, %ecx
    jne 1b

    mov %cr4, %eax                  /* PAE */
    or  $(1 << 5), %eax
    mov %eax, %cr4

    mov $boot_pml4, %eax
    mov %eax, %cr3

    mov $0xC0000080, %ecx           /* EFER.LME */
    rdmsr
    or  $(1 << 8), %eax
    wrmsr

    mov %cr0, %eax                  /* paging + protection */
    or  $0x80000001, %eax
    mov %eax, %cr0

    lgdt boot_gdt_ptr
    ljmp $0x08, $long_mode

    .code64
long_mode:
    mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %ss
    xor %ax, %ax
    mov %ax, %fs
    mov %ax, %gs

    mov $boot_stack_top, %rsp
    xor %rbp, %rbp

    /* zero .bss (page tables live in their own section, not .bss) */
    mov %edi, %r12d                 /* zero-extend: upper halves are undefined after the switch */
    mov %esi, %r13d
    mov $__bss_start, %rdi
    mov $__bss_end, %rcx
    sub %rdi, %rcx
    xor %eax, %eax
    rep stosb

    /* A clean copy of .data for the warm restart (warm.rs): the statics as
       the loader put them, before kmain changes any. Only the boot page
       tables above are already filled; the jump back fills them again. */
    mov $__data_start, %rsi
    mov $__kexec_stash, %rdi
    mov $__data_end, %rcx
    sub %rsi, %rcx
    rep movsb

    mov %r12, %rdi
    mov %r13, %rsi

    call kmain
2:  hlt
    jmp 2b

/*
 * The warm restart (kexec, warm.rs): Neo jumps back into its own entry
 * without the firmware, so memory (and RAD:) stays as it was.
 * %rdi = the Multiboot2 information Neo wrote for itself (below 4 GiB).
 * Interrupts are off, the other processors stopped and the devices' DMA
 * off. Puts .data back as the loader left it, drops to 32-bit protected
 * mode with paging off (what a Multiboot2 loader hands over) and enters
 * pvh_start32 as GRUB does. Runs identity mapped, in the first 1 GiB.
 */
    .section .text.boot, "ax"
    .code64
    .global warm_jump
warm_jump:
    cli
    mov %rdi, %rbx
    lgdt warm_gdt_ptr
    /* CR4: only PAE (no PCID, global pages or others to trip on). */
    mov $0x20, %eax
    mov %rax, %cr4
    /* .data as the loader left it. The stack may lie in .data (the boot
       stack): nothing on it is needed after this. */
    /* The boot stack's guard page is unmapped by now and only ever holds
       zeros: copy around it. */
    mov $__kexec_stash, %rsi
    mov $__data_start, %rdi
    mov $boot_stack_guard, %rcx
    sub %rdi, %rcx
    rep movsb
    add $4096, %rsi
    add $4096, %rdi
    mov $__data_end, %rcx
    sub %rdi, %rcx
    rep movsb
    /* Into 32-bit compatibility mode through the 32-bit code segment. */
    pushq $0x18
    lea 3f(%rip), %rax
    pushq %rax
    lretq
    .code32
3:  mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %ss
    mov %ax, %fs
    mov %ax, %gs
    mov %cr0, %eax                  /* paging off: long mode ends */
    and $0x7FFFFFFF, %eax
    mov %eax, %cr0
    mov $0xC0000080, %ecx           /* EFER.LME off */
    rdmsr
    and $~(1 << 8), %eax
    wrmsr
    mov $0x36d76289, %eax           /* as a Multiboot2 loader */
    jmp pvh_start32
    .code64

    .section .rodata
    .p2align 3
warm_gdt:
    .quad 0
    .quad 0x00AF9A000000FFFF        /* 0x08: 64-bit code */
    .quad 0x00CF92000000FFFF        /* 0x10: data */
    .quad 0x00CF9A000000FFFF        /* 0x18: 32-bit code */
warm_gdt_end:
warm_gdt_ptr:
    .word warm_gdt_end - warm_gdt - 1
    .quad warm_gdt

    .p2align 3
boot_gdt:
    .quad 0
    .quad 0x00AF9A000000FFFF        /* 0x08: 64-bit code */
    .quad 0x00CF92000000FFFF        /* 0x10: data */
boot_gdt_end:
boot_gdt_ptr:
    .word boot_gdt_end - boot_gdt - 1
    .long boot_gdt

    .section .data.boot, "aw"
    .p2align 12
boot_pml4: .fill 512, 8, 0
boot_pdpt: .fill 512, 8, 0
boot_pd:   .fill 512, 8, 0
    /* Unmapped once the kernel has its own page tables, so running off the
       bottom of the boot stack faults instead of overwriting memory. */
    .global boot_stack_guard
boot_stack_guard:
    .fill 4096, 1, 0
boot_stack:
    .fill 16384, 1, 0
boot_stack_top:
