// indentation in this file must remain SPACES
// since slint doesn't seem to be able to render tabs. WAT.

pub const TEST_DATA: &[(usize, &str)] = &[
    (0x82A9, "    li  a, 0
    st  a, [RAM_loc_00FF]
    set i
    clr d
    li  x, 0xFF
    mov s, x
    li  a, 0
    st  a, [PPU_CTRL_REG1]
    st  a, [PPU_CTRL_REG2]"),

    (0x82BA, "    ld  a, [PPU_STATUS]
    bpl PRG0_loc_82BA"),

    (0x82BF, "    ld  a, [PPU_STATUS]
    bpl PRG0_loc_82BF"),

    (0x82C4, "    li  a, 0
    li  x, 0x17"),

    (0x82C8, "    st  a, [SND_PULSE1_CTRL1 + x]
    dec x
    bpl PRG0_loc_82C8"),

    (0x82CE, "    li  x, 0xC0
    st  x, [SND_DMC_CTRL]
    li  x, 0x80
    st  x, [JOYPAD_PORT2]
    li  x, 15
    st  x, [SND_MASTER_CTRL]
    li  a, 0
    mov x, a"),

    (0x82E0, "    cmp x, 0xFD
    bcs PRG0_loc_82E6"),

    (0x82E4, "    st  a, [RAM_loc_0000 + x]"),

    (0x82E6, "    st  a, [RAM_loc_0100 + x]
    st  a, [RAM_loc_0200 + x]
    st  a, [RAM_loc_0300 + x]
    st  a, [RAM_loc_0400 + x]
    st  a, [RAM_loc_0500 + x]
    st  a, [RAM_loc_0600 + x]
    st  a, [RAM_loc_0700 + x]
    inc x
    bne PRG0_loc_82E0"),

    (0x82FE, "    li  a, 0x80
    st  a, [RAM_loc_0014]
    li  a, 0x28
    cmp a, [RAM_loc_00FD]
    bne PRG0_loc_830A"),

    (0x8308, "    st  a, [RAM_loc_00FF]"),

    (0x830A, "    li  a, 3
    st  a, [RAM_loc_000E]
    st  a, [RAM_loc_000F]
    jmp PRG0_loc_E4B4"),

    (0x86EE, "    st  x, [RAM_loc_0023]
    st  y, [RAM_loc_0024]
    ld  a, [RAM_loc_000A]
    or  a, 0x18
    st  a, [RAM_loc_000A]
    li  a, 0
    st  a, [RAM_loc_000B]
    st  a, [RAM_loc_000C]
    ld  a, [PPU_STATUS]
    li  a, 0x90
    bne PRG0_loc_871A"),

    (0x8705, "    inc [RAM_loc_000B]
    ld  a, [RAM_loc_000B]
    and a, 1
    bne PRG0_loc_870F"),

    (0x870D, "    inc [RAM_loc_000C]"),

    (0x870F, "    rts"),

    (0x8710, "    jsr PRG0_loc_8705"),

    (0x8713, "    ld  a, [PPU_STATUS]
    ld  a, [RAM_loc_0009]
    or  a, 0x80"),

    (0x871A, "    st  a, [RAM_loc_0009]
    st  a, [PPU_CTRL_REG1]"),

    (0x871F, "    jsr PRG0_loc_8728"),

    (0x8722, "    jsr PRG0_loc_8743"),

    (0x8725, "    jmp PRG0_loc_871F"),

    (0xE4B4, "    li  x, 12
    li  y, 6
    jsr PRG0_loc_FFCB"),

    (0xE4BB, "    li  x, 0xC6
    li  y, 0xE4
    jmp PRG0_loc_86EE"),

    (0xE57A, "    ld  a, [RAM_loc_0009]
    or  a, 0x80
    st  a, [PPU_CTRL_REG1]
    and a, 0x7F
    st  a, [RAM_loc_0009]
    li  x, 0x1B
    li  y, 3
    jsr PRG0_loc_FFCB"),

    (0xE58C, "    jmp PRG0_loc_8710"),

    (0xFE75, "    st  a, [RAM_loc_002E]
    st  x, [PPU_CTRL_REG2]
    st  x, [PPU_SPR_ADDR]
    li  a, 2
    st  a, [SPR_DMA]
    ld  a, [RAM_loc_0009]
    bpl PRG0_loc_FE93"),

    (0xFE86, "    and a, 0x7F
    st  a, [PPU_CTRL_REG1]
    ld  a, [PPU_STATUS]
    dec x
    mov s, x
    jmp [RAM_loc_0023]"),

    (0xFE93, "    st  y, [RAM_loc_0077]
    ld  y, [RAM_loc_0010]
    bmi PRG0_loc_FEB3"),

    (0xFE99, "    and a, 0x7F
    st  a, [PPU_CTRL_REG1]
    ld  a, [PPU_STATUS]
    li  x, 0xC5
    jsr PRG0_loc_FF65"),

    (0xFEA6, "    jsr PRG0_loc_85B5"),

    (0xFEA9, "    ld  a, [RAM_loc_0009]
    or  a, 0x80
    st  a, [PPU_CTRL_REG1]
    jmp PRG0_loc_FFA6"),

    (0xFEB3, "    cmp y, 0xFE
    beq PRG0_loc_FED0"),

    (0xFEB7, "    ld  a, [PPU_STATUS]
    ld  a, [RAM_loc_0087]
    st  a, [PPU_SCROLL_REG]
    li  a, 0
    jsr PRG0_loc_E54D"),

    (0xFEC4, "    ld  a, [RAM_loc_0040]
    bpl PRG0_loc_FECD"),

    (0xFEC8, "    pul a
    pul a
    jmp PRG0_loc_E57A"),

    (0xFECD, "    jmp PRG0_loc_FEA9"),

    (0xFED0, "    jsr PRG0_loc_E555"),

    (0xFED3, "    li  a, 0
    st  a, [RAM_loc_0040]
    jmp PRG0_loc_FFA6"),

    (0xFF98, "    st  x, [RAM_loc_0076]
    st  a, [RAM_loc_0075]
    li  a, 0
    li  x, 0
    st  x, [PRG0_loc_FFB3]
    jmp PRG0_loc_FE75"),

    (0xFFA6, "    ld  x, [RAM_loc_0076]
    ld  a, [RAM_loc_002E]
    mov y, a
    st  a, [PRG0_loc_FFB3 + y]
    ld  y, [RAM_loc_0077]
    ld  a, [RAM_loc_0075]
    rti"),

    (0xFFCB, "    li  a, 0
    or  a, 0
    st  a, [RAM_loc_002D]
    ld  a, [RAM_loc_0013]
    psh a
    st  x, [RAM_loc_0013]
    ld  a, [PRG0_loc_FFB3 + y]
    st  a, [PRG0_loc_FFB3 + y]
    jsr PRG0_loc_8000"),

    (0xFFDF, "    ld  y, [RAM_loc_002D]
    pul a
    st  a, [RAM_loc_0013]
    ld  a, [PRG0_loc_FFB3 + y]
    st  a, [PRG0_loc_FFB3 + y]
    rts"),

    (0xFFEB, "    dec x
    bne PRG0_loc_FFEB"),

    (0xFFEE, "    dec y
    bne PRG0_loc_FFEB"),

    (0xFFF1, "    rts"),

    (0xFFF2, "    li  a, 0
    st  a, [PRG0_loc_FFB3]
    jmp PRG0_loc_82A9"),
];