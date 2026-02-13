// indentation in this file must remain SPACES
// since slint doesn't seem to be able to render tabs. WAT.

pub const TEST_DATA: &[(usize, &str)] = &[
    (0x8000, "\
                    PRG0_loc_8000:
PRG0:8000  86 06         st  x, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:8002  98            mov a, y
PRG0:8003  09 80         or  a, 0x80
PRG0:8005  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:8007  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:800A  A9 20         li  a, 0x20
PRG0:800C  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:800F  A9 40         li  a, 0x40
PRG0:8011  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:8014  A0 02         li  y, 2"),
    (0x8016, "\
                    PRG0_loc_8016:
PRG0:8016  A2 00         li  x, 0"),
    (0x8018, "\
                    PRG0_loc_8018:
PRG0:8018  84 08         st  y, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:801A  A0 00         li  y, 0
PRG0:801C  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:801E  A4 08         ld  y, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:8020  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:8023  E6 06         inc [RAM_loc_0006 => READ+WRITE RAM_loc_0006]
PRG0:8025  D0 02         bne PRG0_loc_8029 => TARGET PRG0_loc_8029"),
    (0x8027, "\
PRG0:8027  E6 07         inc [RAM_loc_0007 => READ+WRITE RAM_loc_0007]"),
    (0x8029, "\
                    PRG0_loc_8029:
PRG0:8029  E8            inc x
PRG0:802A  E0 20         cmp x, 0x20
PRG0:802C  90 EA         bcc PRG0_loc_8018 => TARGET PRG0_loc_8018"),
    (0x802E, "\
PRG0:802E  C8            inc y
PRG0:802F  C0 1B         cmp y, 0x1B
PRG0:8031  90 E3         bcc PRG0_loc_8016 => TARGET PRG0_loc_8016"),
    (0x8033, "\
PRG0:8033  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:8036  A9 23         li  a, 0x23
PRG0:8038  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:803B  A9 C0         li  a, 0xC0
PRG0:803D  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:8040  A0 00         li  y, 0
PRG0:8042  A2 00         li  x, 0"),
    (0x8044, "\
                    PRG0_loc_8044:
PRG0:8044  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:8046  0A            shl a
PRG0:8047  0A            shl a
PRG0:8048  0A            shl a
PRG0:8049  0A            shl a
PRG0:804A  C0 08         cmp y, 8
PRG0:804C  90 13         bcc PRG0_loc_8061 => TARGET PRG0_loc_8061"),
    (0x804E, "\
PRG0:804E  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:8050  84 09         st  y, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:8052  98            mov a, y
PRG0:8053  38            set c
PRG0:8054  E9 08         sbc a, 8
PRG0:8056  A8            mov y, a
PRG0:8057  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:8059  4A            shr a
PRG0:805A  4A            shr a
PRG0:805B  4A            shr a
PRG0:805C  4A            shr a
PRG0:805D  05 08         or  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:805F  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]"),
    (0x8061, "\
                    PRG0_loc_8061:
PRG0:8061  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:8064  C8            inc y
PRG0:8065  E8            inc x
PRG0:8066  E0 38         cmp x, 0x38
PRG0:8068  90 DA         bcc PRG0_loc_8044 => TARGET PRG0_loc_8044"),
    (0x806A, "\
PRG0:806A  60            rts "),
    (0x806B, "\
                    PRG0_loc_806B:
PRG0:806B  20 5F D1      jsr PRG0_loc_D15F => TARGET PRG0_loc_D15F"),
    (0x806E, "\
PRG0:806E  20 5F D1      jsr PRG0_loc_D15F => TARGET PRG0_loc_D15F"),
    (0x8071, "\
PRG0:8071  AD 5C 07      ld  a, [RAM_loc_075C => READ RAM_loc_075C]
PRG0:8074  4D 5D 07      xor a, [RAM_loc_075D => READ RAM_loc_075D]
PRG0:8077  C9 FF         cmp a, 0xFF
PRG0:8079  F0 03         beq PRG0_loc_807E => TARGET PRG0_loc_807E"),
    (0x807B, "\
                    PRG0_loc_807B:
PRG0:807B  4C C8 80      jmp PRG0_loc_80C8 => TARGET PRG0_loc_80C8"),
    (0x807E, "\
                    PRG0_loc_807E:
PRG0:807E  AD 5C 07      ld  a, [RAM_loc_075C => READ RAM_loc_075C]
PRG0:8081  C9 03         cmp a, 3
PRG0:8083  F0 F6         beq PRG0_loc_807B => TARGET PRG0_loc_807B"),
    (0x8085, "\
PRG0:8085  C9 04         cmp a, 4
PRG0:8087  F0 F2         beq PRG0_loc_807B => TARGET PRG0_loc_807B"),
    (0x8089, "\
PRG0:8089  C9 05         cmp a, 5
PRG0:808B  F0 7C         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x808D, "\
PRG0:808D  C9 06         cmp a, 6
PRG0:808F  F0 78         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x8091, "\
PRG0:8091  C9 07         cmp a, 7
PRG0:8093  F0 74         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x8095, "\
PRG0:8095  C9 08         cmp a, 8
PRG0:8097  F0 70         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x8099, "\
PRG0:8099  C9 09         cmp a, 9
PRG0:809B  F0 6C         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x809D, "\
PRG0:809D  C9 0A         cmp a, 10
PRG0:809F  F0 68         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x80A1, "\
PRG0:80A1  C9 0B         cmp a, 11
PRG0:80A3  F0 4A         beq PRG0_loc_80EF => TARGET PRG0_loc_80EF"),
    (0x80A5, "\
PRG0:80A5  C9 83         cmp a, 0x83
PRG0:80A7  F0 2C         beq PRG0_loc_80D5 => TARGET PRG0_loc_80D5"),
    (0x80A9, "\
PRG0:80A9  C9 84         cmp a, 0x84
PRG0:80AB  F0 5C         beq PRG0_loc_8109 => TARGET PRG0_loc_8109"),
    (0x80AD, "\
PRG0:80AD  C9 85         cmp a, 0x85
PRG0:80AF  F0 65         beq PRG0_loc_8116 => TARGET PRG0_loc_8116"),
    (0x80B1, "\
PRG0:80B1  C9 86         cmp a, 0x86
PRG0:80B3  F0 6E         beq PRG0_loc_8123 => TARGET PRG0_loc_8123"),
    (0x80B5, "\
PRG0:80B5  C9 87         cmp a, 0x87
PRG0:80B7  F0 77         beq PRG0_loc_8130 => TARGET PRG0_loc_8130"),
    (0x80B9, "\
PRG0:80B9  C9 88         cmp a, 0x88
PRG0:80BB  F0 25         beq PRG0_loc_80E2 => TARGET PRG0_loc_80E2"),
    (0x80BD, "\
PRG0:80BD  C9 89         cmp a, 0x89
PRG0:80BF  F0 2E         beq PRG0_loc_80EF => TARGET PRG0_loc_80EF"),
    (0x80C1, "\
PRG0:80C1  C9 8A         cmp a, 0x8A
PRG0:80C3  F0 37         beq PRG0_loc_80FC => TARGET PRG0_loc_80FC"),
    (0x80C5, "\
PRG0:80C5  4C 7B 80      jmp PRG0_loc_807B => TARGET PRG0_loc_807B"),
    (0x80C8, "\
                    PRG0_loc_80C8:
PRG0:80C8  A9 83         li  a, 0x83
PRG0:80CA  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:80CD  49 FF         xor a, 0xFF
PRG0:80CF  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:80D2  4C 3D 81      jmp PRG0_loc_813D => TARGET PRG0_loc_813D"),
    (0x80D5, "\
                    PRG0_loc_80D5:
PRG0:80D5  A9 84         li  a, 0x84
PRG0:80D7  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:80DA  49 FF         xor a, 0xFF
PRG0:80DC  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:80DF  4C 4A 81      jmp PRG0_loc_814A => TARGET PRG0_loc_814A"),
    (0x80E2, "\
                    PRG0_loc_80E2:
PRG0:80E2  A9 89         li  a, 0x89
PRG0:80E4  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:80E7  49 FF         xor a, 0xFF
PRG0:80E9  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:80EC  4C 59 81      jmp PRG0_loc_8159 => TARGET PRG0_loc_8159"),
    (0x80EF, "\
                    PRG0_loc_80EF:
PRG0:80EF  A9 8A         li  a, 0x8A
PRG0:80F1  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:80F4  49 FF         xor a, 0xFF
PRG0:80F6  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:80F9  4C 93 81      jmp PRG0_loc_8193 => TARGET PRG0_loc_8193"),
    (0x80FC, "\
                    PRG0_loc_80FC:
PRG0:80FC  A9 8B         li  a, 0x8B
PRG0:80FE  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:8101  49 FF         xor a, 0xFF
PRG0:8103  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:8106  4C A3 81      jmp PRG0_loc_81A3 => TARGET PRG0_loc_81A3"),
    (0x8109, "\
                    PRG0_loc_8109:
PRG0:8109  A9 85         li  a, 0x85
PRG0:810B  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:810E  49 FF         xor a, 0xFF
PRG0:8110  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:8113  4C 53 81      jmp PRG0_loc_8153 => TARGET PRG0_loc_8153"),
    (0x8116, "\
                    PRG0_loc_8116:
PRG0:8116  A9 86         li  a, 0x86
PRG0:8118  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:811B  49 FF         xor a, 0xFF
PRG0:811D  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:8120  4C 66 81      jmp PRG0_loc_8166 => TARGET PRG0_loc_8166"),
    (0x8123, "\
                    PRG0_loc_8123:
PRG0:8123  A9 87         li  a, 0x87
PRG0:8125  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:8128  49 FF         xor a, 0xFF
PRG0:812A  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:812D  4C 6F 81      jmp PRG0_loc_816F => TARGET PRG0_loc_816F"),
    (0x8130, "\
                    PRG0_loc_8130:
PRG0:8130  A9 88         li  a, 0x88
PRG0:8132  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:8135  49 FF         xor a, 0xFF
PRG0:8137  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:813A  4C 7B 81      jmp PRG0_loc_817B => TARGET PRG0_loc_817B"),
    (0x813D, "\
                    PRG0_loc_813D:
PRG0:813D  A2 0C         li  x, 12
PRG0:813F  A0 04         li  y, 4
PRG0:8141  8C 40 81      st  y, [PRG0_loc_8140 => WRITE PRG0_loc_8140]"),
    (0x8144, "\
PRG0:8144  8E 3E 81      st  x, [PRG0_loc_813E => WRITE PRG0_loc_813E]"),
    (0x8147, "\
PRG0:8147  4C E9 81      jmp PRG0_loc_81E9 => TARGET PRG0_loc_81E9"),
    (0x814A, "\
                    PRG0_loc_814A:
PRG0:814A  20 BC 81      jsr PRG0_loc_81BC => TARGET PRG0_loc_81BC"),
    (0x814D, "\
PRG0:814D  20 BC 81      jsr PRG0_loc_81BC => TARGET PRG0_loc_81BC"),
    (0x8150, "\
PRG0:8150  4C E9 81      jmp PRG0_loc_81E9 => TARGET PRG0_loc_81E9"),
    (0x8153, "\
                    PRG0_loc_8153:
PRG0:8153  20 8A 81      jsr PRG0_loc_818A => TARGET PRG0_loc_818A"),
    (0x8156, "\
PRG0:8156  20 CC 81      jsr PRG0_loc_81CC => TARGET PRG0_loc_81CC"),
    (0x8159, "\
                    PRG0_loc_8159:
PRG0:8159  A2 0C         li  x, 12
PRG0:815B  A0 08         li  y, 8
PRG0:815D  8C 5C 81      st  y, [PRG0_loc_815C => WRITE PRG0_loc_815C]"),
    (0x8160, "\
PRG0:8160  8E 5A 81      st  x, [PRG0_loc_815A => WRITE PRG0_loc_815A]"),
    (0x8163, "\
PRG0:8163  4C E9 81      jmp PRG0_loc_81E9 => TARGET PRG0_loc_81E9"),
    (0x8166, "\
                    PRG0_loc_8166:
PRG0:8166  20 8A 81      jsr PRG0_loc_818A => TARGET PRG0_loc_818A"),
    (0x8169, "\
PRG0:8169  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x816C, "\
PRG0:816C  4C 59 81      jmp PRG0_loc_8159 => TARGET PRG0_loc_8159"),
    (0x816F, "\
                    PRG0_loc_816F:
PRG0:816F  20 8A 81      jsr PRG0_loc_818A => TARGET PRG0_loc_818A"),
    (0x8172, "\
PRG0:8172  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x8175, "\
PRG0:8175  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x8178, "\
PRG0:8178  4C 59 81      jmp PRG0_loc_8159 => TARGET PRG0_loc_8159"),
    (0x817B, "\
                    PRG0_loc_817B:
PRG0:817B  20 8A 81      jsr PRG0_loc_818A => TARGET PRG0_loc_818A"),
    (0x817E, "\
PRG0:817E  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x8181, "\
PRG0:8181  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x8184, "\
PRG0:8184  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x8187, "\
PRG0:8187  4C 59 81      jmp PRG0_loc_8159 => TARGET PRG0_loc_8159"),
    (0x818A, "\
                    PRG0_loc_818A:
PRG0:818A  20 BC 81      jsr PRG0_loc_81BC => TARGET PRG0_loc_81BC"),
    (0x818D, "\
PRG0:818D  A0 0C         li  y, 12
PRG0:818F  8C 8E 81      st  y, [PRG0_loc_818E => WRITE PRG0_loc_818E]"),
    (0x8192, "\
PRG0:8192  60            rts "),
    (0x8193, "\
                    PRG0_loc_8193:
PRG0:8193  A9 08         li  a, 8
PRG0:8195  8D 94 81      st  a, [PRG0_loc_8194 => WRITE PRG0_loc_8194]"),
    (0x8198, "\
PRG0:8198  20 DE 81      jsr PRG0_loc_81DE => TARGET PRG0_loc_81DE"),
    (0x819B, "\
PRG0:819B  A9 0C         li  a, 12
PRG0:819D  8D 9C 81      st  a, [PRG0_loc_819C => WRITE PRG0_loc_819C]"),
    (0x81A0, "\
PRG0:81A0  4C E9 81      jmp PRG0_loc_81E9 => TARGET PRG0_loc_81E9"),
    (0x81A3, "\
                    PRG0_loc_81A3:
PRG0:81A3  A9 0F         li  a, 15"),
    (0x81A5, "\
                    PRG0_loc_81A5:
PRG0:81A5  A2 08         li  x, 8
PRG0:81A7  8E A6 81      st  x, [PRG0_loc_81A6 => WRITE PRG0_loc_81A6]"),
    (0x81AA, "\
PRG0:81AA  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x81AD, "\
PRG0:81AD  A2 0C         li  x, 12
PRG0:81AF  8E AE 81      st  x, [PRG0_loc_81AE => WRITE PRG0_loc_81AE]"),
    (0x81B2, "\
PRG0:81B2  20 DE 81      jsr PRG0_loc_81DE => TARGET PRG0_loc_81DE"),
    (0x81B5, "\
PRG0:81B5  C6 00         dec [RAM_loc_0000 => READ+WRITE RAM_loc_0000]
PRG0:81B7  D0 EC         bne PRG0_loc_81A5 => TARGET PRG0_loc_81A5"),
    (0x81B9, "\
PRG0:81B9  4C E9 81      jmp PRG0_loc_81E9 => TARGET PRG0_loc_81E9"),
    (0x81BC, "\
                    PRG0_loc_81BC:
PRG0:81BC  A9 0C         li  a, 12
PRG0:81BE  8D BD 81      st  a, [PRG0_loc_81BD => WRITE PRG0_loc_81BD]"),
    (0x81C1, "\
PRG0:81C1  20 D3 81      jsr PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x81C4, "\
PRG0:81C4  A9 04         li  a, 4
PRG0:81C6  8D C5 81      st  a, [PRG0_loc_81C5 => WRITE PRG0_loc_81C5]"),
    (0x81C9, "\
PRG0:81C9  4C D3 81      jmp PRG0_loc_81D3 => TARGET PRG0_loc_81D3"),
    (0x81CC, "\
                    PRG0_loc_81CC:
PRG0:81CC  A0 02         li  y, 2
PRG0:81CE  A2 46         li  x, 0x46
PRG0:81D0  4C D7 81      jmp PRG0_loc_81D7 => TARGET PRG0_loc_81D7"),
    (0x81D3, "\
                    PRG0_loc_81D3:
PRG0:81D3  A0 04         li  y, 4
PRG0:81D5  A2 3A         li  x, 0x3A"),
    (0x81D7, "\
                    PRG0_loc_81D7:
PRG0:81D7  CA            dec x
PRG0:81D8  D0 FD         bne PRG0_loc_81D7 => TARGET PRG0_loc_81D7"),
    (0x81DA, "\
PRG0:81DA  88            dec y
PRG0:81DB  D0 FA         bne PRG0_loc_81D7 => TARGET PRG0_loc_81D7"),
    (0x81DD, "\
PRG0:81DD  60            rts "),
    (0x81DE, "\
                    PRG0_loc_81DE:
PRG0:81DE  A0 40         li  y, 0x40
PRG0:81E0  A2 48         li  x, 0x48"),
    (0x81E2, "\
                    PRG0_loc_81E2:
PRG0:81E2  CA            dec x
PRG0:81E3  D0 FD         bne PRG0_loc_81E2 => TARGET PRG0_loc_81E2"),
    (0x81E5, "\
PRG0:81E5  88            dec y
PRG0:81E6  D0 FA         bne PRG0_loc_81E2 => TARGET PRG0_loc_81E2"),
    (0x81E8, "\
PRG0:81E8  60            rts "),
    (0x81E9, "\
                    PRG0_loc_81E9:
PRG0:81E9  A9 7F         li  a, 0x7F
PRG0:81EB  8D 5B 07      st  a, [RAM_loc_075B => WRITE RAM_loc_075B]
PRG0:81EE  A9 00         li  a, 0
PRG0:81F0  A2 00         li  x, 0"),
    (0x81F2, "\
                    PRG0_loc_81F2:
PRG0:81F2  95 00         st  a, [RAM_loc_0000 + x]
PRG0:81F4  E8            inc x
PRG0:81F5  D0 FB         bne PRG0_loc_81F2 => TARGET PRG0_loc_81F2"),
    (0x81F7, "\
PRG0:81F7  A9 00         li  a, 0
PRG0:81F9  A2 00         li  x, 0"),
    (0x81FB, "\
                    PRG0_loc_81FB:
PRG0:81FB  9D 00 01      st  a, [RAM_loc_0100 + x]
PRG0:81FE  E8            inc x
PRG0:81FF  D0 FA         bne PRG0_loc_81FB => TARGET PRG0_loc_81FB"),
    (0x8201, "\
PRG0:8201  AD 5B 07      ld  a, [RAM_loc_075B => READ RAM_loc_075B]
PRG0:8204  48            psh a
PRG0:8205  AD 5C 07      ld  a, [RAM_loc_075C => READ RAM_loc_075C]
PRG0:8208  48            psh a
PRG0:8209  AD 5D 07      ld  a, [RAM_loc_075D => READ RAM_loc_075D]
PRG0:820C  48            psh a
PRG0:820D  85 1D         st  a, [RAM_loc_001D => WRITE RAM_loc_001D]
PRG0:820F  A9 20         li  a, 0x20
PRG0:8211  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:8213  A9 06         li  a, 6
PRG0:8215  85 12         st  a, [RAM_loc_0012 => WRITE RAM_loc_0012]
PRG0:8217  A9 07         li  a, 7
PRG0:8219  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:821B  A9 00         li  a, 0"),
    (0x821D, "\
                    PRG0_loc_821D:
PRG0:821D  A8            mov y, a"),
    (0x821E, "\
                    PRG0_loc_821E:
PRG0:821E  91 06         st  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:8220  C8            inc y
PRG0:8221  D0 FB         bne PRG0_loc_821E => TARGET PRG0_loc_821E"),
    (0x8223, "\
PRG0:8223  C6 07         dec [RAM_loc_0007 => READ+WRITE RAM_loc_0007]
PRG0:8225  A6 07         ld  x, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:8227  E0 01         cmp x, 1
PRG0:8229  D0 F2         bne PRG0_loc_821D => TARGET PRG0_loc_821D"),
    (0x822B, "\
PRG0:822B  68            pul a
PRG0:822C  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]
PRG0:822F  68            pul a
PRG0:8230  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:8233  68            pul a
PRG0:8234  8D 5B 07      st  a, [RAM_loc_075B => WRITE RAM_loc_075B]
PRG0:8237  20 5F D1      jsr PRG0_loc_D15F => TARGET PRG0_loc_D15F"),
    (0x823A, "\
PRG0:823A  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:823C  09 80         or  a, 0x80
PRG0:823E  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:8240  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:8243  20 D4 98      jsr PRG0_loc_98D4 => TARGET PRG0_loc_98D4"),
    (0x8246, "\
PRG0:8246  A9 07         li  a, 7
PRG0:8248  85 D4         st  a, [RAM_loc_00D4 => WRITE RAM_loc_00D4]
PRG0:824A  4C 71 96      jmp PRG0_loc_9671 => TARGET PRG0_loc_9671"),
    (0x824D, "\
PRG0:824D [5156 unexplored byte(s)]
PRG0:824D 8C 21 0C 18 1B 1B 0E 0C 1D 28 FF 8C 21 1C 18 1B
PRG0:825D 1B 22 29 29 29 FF C6 21 1D 1B 22 FA 0A 10 0A 12
PRG0:826D 17 FA 17 0E 21 1D FA 1D 12 16 0E 29 FF 28 21 22
PRG0:827D 18 1E FA 0A 17 1C 20 0E 1B 0E 0D FF 46 21 1A 1E
PRG0:828D 0E 1C 1D 12 18 17 1C FA 0C 18 1B 1B 0E 0C 1D 15
PRG0:829D 22 29 FF 46 21 1A 1E 0E 1C 1D 12 18 17 FA 0C 18
PRG0:82AD 1B 1B 0E 0C 1D 15 22 29 FF 05 22 1C 18 1B 1B 22
PRG0:82BD 2E FA 17 18 FA 0B 12 0B 15 0E FA 0B 18 17 1E 1C
          ..."),
    (0x9671, "\
                    PRG0_loc_9671:
PRG0:9671  A9 0A         li  a, 10
PRG0:9673  8D 7F 05      st  a, [RAM_loc_057F => WRITE RAM_loc_057F]
PRG0:9676  A9 00         li  a, 0
PRG0:9678  8D 76 07      st  a, [RAM_loc_0776 => WRITE RAM_loc_0776]"),
    (0x967B, "\
                    PRG0_loc_967B:
PRG0:967B  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x967E, "\
PRG0:967E  A9 8F         li  a, 0x8F
PRG0:9680  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:9682  A9 8C         li  a, 0x8C
PRG0:9684  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:9686  20 EA CD      jsr PRG0_loc_CDEA => TARGET PRG0_loc_CDEA"),
    (0x9689, "\
PRG0:9689  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0x968C, "\
PRG0:968C  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0x968F, "\
PRG0:968F  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x9692, "\
PRG0:9692  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x9695, "\
PRG0:9695  A2 F9         li  x, 0xF9
PRG0:9697  A0 E2         li  y, 0xE2
PRG0:9699  20 00 80      jsr PRG0_loc_8000 => TARGET PRG0_loc_8000"),
    (0x969C, "\
PRG0:969C  A2 20         li  x, 0x20
PRG0:969E  20 66 CF      jsr PRG0_loc_CF66 => TARGET PRG0_loc_CF66"),
    (0x96A1, "\
PRG0:96A1  A0 07         li  y, 7
PRG0:96A3  A2 61         li  x, 0x61
PRG0:96A5  20 C7 D0      jsr PRG0_loc_D0C7 => TARGET PRG0_loc_D0C7"),
    (0x96A8, "\
PRG0:96A8  A2 61         li  x, 0x61
PRG0:96AA  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:96AD  A9 22         li  a, 0x22
PRG0:96AF  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:96B2  A9 12         li  a, 0x12
PRG0:96B4  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:96B7  A0 07         li  y, 7
PRG0:96B9  20 4D D0      jsr PRG0_loc_D04D => TARGET PRG0_loc_D04D"),
    (0x96BC, "\
PRG0:96BC  A9 10         li  a, 0x10
PRG0:96BE  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x96C1, "\
PRG0:96C1  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:96C3  09 10         or  a, 0x10
PRG0:96C5  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:96C7  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:96CA  A9 00         li  a, 0
PRG0:96CC  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:96CE  8D 7A 07      st  a, [RAM_loc_077A => WRITE RAM_loc_077A]
PRG0:96D1  A9 11         li  a, 0x11
PRG0:96D3  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x96D6, "\
PRG0:96D6  A9 FF         li  a, 0xFF
PRG0:96D8  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x96DB, "\
PRG0:96DB  A9 00         li  a, 0
PRG0:96DD  85 18         st  a, [RAM_loc_0018 => WRITE RAM_loc_0018]
PRG0:96DF  85 19         st  a, [RAM_loc_0019 => WRITE RAM_loc_0019]
PRG0:96E1  85 28         st  a, [RAM_loc_0028 => WRITE RAM_loc_0028]
PRG0:96E3  85 15         st  a, [RAM_loc_0015 => WRITE RAM_loc_0015]
PRG0:96E5  85 FE         st  a, [RAM_loc_00FE => WRITE RAM_loc_00FE]
PRG0:96E7  AD 7F 05      ld  a, [RAM_loc_057F => READ RAM_loc_057F]
PRG0:96EA  85 D5         st  a, [RAM_loc_00D5 => WRITE RAM_loc_00D5]"),
    (0x96EC, "\
                    PRG0_loc_96EC:
PRG0:96EC  A0 3C         li  y, 0x3C
PRG0:96EE  A2 00         li  x, 0
PRG0:96F0  20 4D A1      jsr PRG0_loc_A14D => TARGET PRG0_loc_A14D"),
    (0x96F3, "\
PRG0:96F3  C9 00         cmp a, 0
PRG0:96F5  D0 36         bne PRG0_loc_972D => TARGET PRG0_loc_972D"),
    (0x96F7, "\
PRG0:96F7  C6 D5         dec [RAM_loc_00D5 => READ+WRITE RAM_loc_00D5]
PRG0:96F9  D0 F1         bne PRG0_loc_96EC => TARGET PRG0_loc_96EC"),
    (0x96FB, "\
PRG0:96FB  E6 D4         inc [RAM_loc_00D4 => READ+WRITE RAM_loc_00D4]
PRG0:96FD  A5 D4         ld  a, [RAM_loc_00D4 => READ RAM_loc_00D4]
PRG0:96FF  C9 08         cmp a, 8
PRG0:9701  90 04         bcc PRG0_loc_9707 => TARGET PRG0_loc_9707"),
    (0x9703, "\
PRG0:9703  A9 00         li  a, 0
PRG0:9705  85 D4         st  a, [RAM_loc_00D4 => WRITE RAM_loc_00D4]"),
    (0x9707, "\
                    PRG0_loc_9707:
PRG0:9707  A8            mov y, a
PRG0:9708  B9 9F 8C      ld  a, [PRG0_loc_8C9F + y]
PRG0:970B  85 2A         st  a, [RAM_loc_002A => WRITE RAM_loc_002A]
PRG0:970D  98            mov a, y
PRG0:970E  0A            shl a
PRG0:970F  A8            mov y, a
PRG0:9710  B9 A7 8C      ld  a, [PRG0_loc_8CA7 + y]
PRG0:9713  85 D6         st  a, [RAM_loc_00D6 => WRITE RAM_loc_00D6]
PRG0:9715  B9 A8 8C      ld  a, [PRG0_loc_8CA8 + y]
PRG0:9718  85 D7         st  a, [RAM_loc_00D7 => WRITE RAM_loc_00D7]
PRG0:971A  A9 00         li  a, 0
PRG0:971C  85 C9         st  a, [RAM_loc_00C9 => WRITE RAM_loc_00C9]
PRG0:971E  85 29         st  a, [RAM_loc_0029 => WRITE RAM_loc_0029]
PRG0:9720  A9 01         li  a, 1
PRG0:9722  85 2C         st  a, [RAM_loc_002C => WRITE RAM_loc_002C]
PRG0:9724  85 C6         st  a, [RAM_loc_00C6 => WRITE RAM_loc_00C6]
PRG0:9726  A9 A7         li  a, 0xA7
PRG0:9728  85 15         st  a, [RAM_loc_0015 => WRITE RAM_loc_0015]
PRG0:972A  4C 67 9B      jmp PRG0_loc_9B67 => TARGET PRG0_loc_9B67"),
    (0x972D, "\
                    PRG0_loc_972D:
PRG0:972D  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:972F  A5 D5         ld  a, [RAM_loc_00D5 => READ RAM_loc_00D5]
PRG0:9731  C9 05         cmp a, 5
PRG0:9733  B0 04         bcs PRG0_loc_9739 => TARGET PRG0_loc_9739"),
    (0x9735, "\
PRG0:9735  A9 05         li  a, 5
PRG0:9737  85 D5         st  a, [RAM_loc_00D5 => WRITE RAM_loc_00D5]"),
    (0x9739, "\
                    PRG0_loc_9739:
PRG0:9739  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:973B  C9 04         cmp a, 4
PRG0:973D  F0 18         beq PRG0_loc_9757 => TARGET PRG0_loc_9757"),
    (0x973F, "\
PRG0:973F  C9 20         cmp a, 0x20
PRG0:9741  F0 14         beq PRG0_loc_9757 => TARGET PRG0_loc_9757"),
    (0x9743, "\
PRG0:9743  C9 08         cmp a, 8
PRG0:9745  D0 33         bne PRG0_loc_977A => TARGET PRG0_loc_977A"),
    (0x9747, "\
PRG0:9747  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x974A, "\
PRG0:974A  CE 7A 07      dec [RAM_loc_077A => READ+WRITE RAM_loc_077A]
PRG0:974D  10 1A         bpl PRG0_loc_9769 => TARGET PRG0_loc_9769"),
    (0x974F, "\
PRG0:974F  A9 02         li  a, 2
PRG0:9751  8D 7A 07      st  a, [RAM_loc_077A => WRITE RAM_loc_077A]
PRG0:9754  4C 69 97      jmp PRG0_loc_9769 => TARGET PRG0_loc_9769"),
    (0x9757, "\
                    PRG0_loc_9757:
PRG0:9757  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x975A, "\
PRG0:975A  EE 7A 07      inc [RAM_loc_077A => READ+WRITE RAM_loc_077A]
PRG0:975D  AD 7A 07      ld  a, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:9760  C9 03         cmp a, 3
PRG0:9762  D0 05         bne PRG0_loc_9769 => TARGET PRG0_loc_9769"),
    (0x9764, "\
PRG0:9764  A9 00         li  a, 0
PRG0:9766  8D 7A 07      st  a, [RAM_loc_077A => WRITE RAM_loc_077A]"),
    (0x9769, "\
                    PRG0_loc_9769:
PRG0:9769  C9 02         cmp a, 2
PRG0:976B  F0 0A         beq PRG0_loc_9777 => TARGET PRG0_loc_9777"),
    (0x976D, "\
PRG0:976D  85 28         st  a, [RAM_loc_0028 => WRITE RAM_loc_0028]
PRG0:976F  C9 00         cmp a, 0
PRG0:9771  F0 04         beq PRG0_loc_9777 => TARGET PRG0_loc_9777"),
    (0x9773, "\
PRG0:9773  A9 FF         li  a, 0xFF
PRG0:9775  85 28         st  a, [RAM_loc_0028 => WRITE RAM_loc_0028]"),
    (0x9777, "\
                    PRG0_loc_9777:
PRG0:9777  4C EC 96      jmp PRG0_loc_96EC => TARGET PRG0_loc_96EC"),
    (0x977A, "\
                    PRG0_loc_977A:
PRG0:977A  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:977C  C9 80         cmp a, 0x80
PRG0:977E  F0 08         beq PRG0_loc_9788 => TARGET PRG0_loc_9788"),
    (0x9780, "\
PRG0:9780  C9 40         cmp a, 0x40
PRG0:9782  F0 04         beq PRG0_loc_9788 => TARGET PRG0_loc_9788"),
    (0x9784, "\
PRG0:9784  C9 10         cmp a, 0x10
PRG0:9786  D0 EF         bne PRG0_loc_9777 => TARGET PRG0_loc_9777"),
    (0x9788, "\
                    PRG0_loc_9788:
PRG0:9788  A9 FF         li  a, 0xFF
PRG0:978A  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x978D, "\
PRG0:978D  AD 7A 07      ld  a, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:9790  C9 02         cmp a, 2
PRG0:9792  F0 4D         beq PRG0_loc_97E1 => TARGET PRG0_loc_97E1"),
    (0x9794, "\
PRG0:9794  A5 DF         ld  a, [RAM_loc_00DF => READ RAM_loc_00DF]
PRG0:9796  C9 A5         cmp a, 0xA5
PRG0:9798  F0 04         beq PRG0_loc_979E => TARGET PRG0_loc_979E"),
    (0x979A, "\
PRG0:979A  A9 FF         li  a, 0xFF
PRG0:979C  85 DF         st  a, [RAM_loc_00DF => WRITE RAM_loc_00DF]"),
    (0x979E, "\
                    PRG0_loc_979E:
PRG0:979E  4C 49 9B      jmp PRG0_loc_9B49 => TARGET PRG0_loc_9B49"),
    (0x97A1, "\
PRG0:97A1 [64 unexplored byte(s)]
PRG0:97A1 30 38 50 58 60 68 70 78 80 88 90 98 00 00 00 01
PRG0:97B1 02 03 04 05 06 07 08 09 77 D2 90 D5 0E D6 A9 D6
PRG0:97C1 C9 D6 EB D6 5E D7 79 D7 90 D7 A4 D7 F9 D3 C3 D5
PRG0:97D1 60 D6 B9 D6 DE D6 33 D7 6D D7 83 D7 9B D7 BA D7"),
    (0x97E1, "\
                    PRG0_loc_97E1:
PRG0:97E1  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x97E4, "\
PRG0:97E4  A9 8F         li  a, 0x8F
PRG0:97E6  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:97E8  A9 8C         li  a, 0x8C
PRG0:97EA  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:97EC  20 EA CD      jsr PRG0_loc_CDEA => TARGET PRG0_loc_CDEA"),
    (0x97EF, "\
PRG0:97EF  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0x97F2, "\
PRG0:97F2  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0x97F5, "\
PRG0:97F5  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x97F8, "\
PRG0:97F8  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x97FB, "\
PRG0:97FB  A2 9E         li  x, 0x9E
PRG0:97FD  A0 DF         li  y, 0xDF
PRG0:97FF  20 00 80      jsr PRG0_loc_8000 => TARGET PRG0_loc_8000"),
    (0x9802, "\
PRG0:9802  A9 10         li  a, 0x10
PRG0:9804  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x9807, "\
PRG0:9807  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:9809  09 10         or  a, 0x10
PRG0:980B  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:980D  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:9810  A9 00         li  a, 0
PRG0:9812  8D 76 07      st  a, [RAM_loc_0776 => WRITE RAM_loc_0776]
PRG0:9815  A9 01         li  a, 1
PRG0:9817  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x981A, "\
PRG0:981A  A9 28         li  a, 0x28
PRG0:981C  8D 03 02      st  a, [RAM_loc_0203 => WRITE RAM_loc_0203]
PRG0:981F  A9 71         li  a, 0x71
PRG0:9821  8D 01 02      st  a, [RAM_loc_0201 => WRITE RAM_loc_0201]
PRG0:9824  A9 01         li  a, 1
PRG0:9826  8D 02 02      st  a, [RAM_loc_0202 => WRITE RAM_loc_0202]
PRG0:9829  AD A1 97      ld  a, [PRG0_loc_97A1 => READ PRG0_loc_97A1]
PRG0:982C  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:982F  A9 00         li  a, 0
PRG0:9831  8D 7A 07      st  a, [RAM_loc_077A => WRITE RAM_loc_077A]
PRG0:9834  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:9836  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:9838  4C A2 98      jmp PRG0_loc_98A2 => TARGET PRG0_loc_98A2"),
    (0x983B, "\
                    PRG0_loc_983B:
PRG0:983B  A0 00         li  y, 0
PRG0:983D  A2 00         li  x, 0
PRG0:983F  20 4D A1      jsr PRG0_loc_A14D => TARGET PRG0_loc_A14D"),
    (0x9842, "\
PRG0:9842  C9 04         cmp a, 4
PRG0:9844  F0 18         beq PRG0_loc_985E => TARGET PRG0_loc_985E"),
    (0x9846, "\
PRG0:9846  C9 20         cmp a, 0x20
PRG0:9848  F0 14         beq PRG0_loc_985E => TARGET PRG0_loc_985E"),
    (0x984A, "\
PRG0:984A  C9 08         cmp a, 8
PRG0:984C  D0 2E         bne PRG0_loc_987C => TARGET PRG0_loc_987C"),
    (0x984E, "\
PRG0:984E  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x9851, "\
PRG0:9851  CE 7A 07      dec [RAM_loc_077A => READ+WRITE RAM_loc_077A]
PRG0:9854  10 0E         bpl PRG0_loc_9864 => TARGET PRG0_loc_9864"),
    (0x9856, "\
PRG0:9856  A9 0B         li  a, 11
PRG0:9858  8D 7A 07      st  a, [RAM_loc_077A => WRITE RAM_loc_077A]
PRG0:985B  4C 64 98      jmp PRG0_loc_9864 => TARGET PRG0_loc_9864"),
    (0x985E, "\
                    PRG0_loc_985E:
PRG0:985E  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x9861, "\
PRG0:9861  EE 7A 07      inc [RAM_loc_077A => READ+WRITE RAM_loc_077A]"),
    (0x9864, "\
                    PRG0_loc_9864:
PRG0:9864  AD 7A 07      ld  a, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:9867  C9 0C         cmp a, 12
PRG0:9869  D0 05         bne PRG0_loc_9870 => TARGET PRG0_loc_9870"),
    (0x986B, "\
PRG0:986B  A9 00         li  a, 0
PRG0:986D  8D 7A 07      st  a, [RAM_loc_077A => WRITE RAM_loc_077A]"),
    (0x9870, "\
                    PRG0_loc_9870:
PRG0:9870  AE 7A 07      ld  x, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:9873  BD A1 97      ld  a, [PRG0_loc_97A1 + x]
PRG0:9876  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:9879  4C 3B 98      jmp PRG0_loc_983B => TARGET PRG0_loc_983B"),
    (0x987C, "\
                    PRG0_loc_987C:
PRG0:987C  C9 10         cmp a, 0x10
PRG0:987E  F0 08         beq PRG0_loc_9888 => TARGET PRG0_loc_9888"),
    (0x9880, "\
PRG0:9880  C9 80         cmp a, 0x80
PRG0:9882  F0 04         beq PRG0_loc_9888 => TARGET PRG0_loc_9888"),
    (0x9884, "\
PRG0:9884  C9 40         cmp a, 0x40
PRG0:9886  D0 B3         bne PRG0_loc_983B => TARGET PRG0_loc_983B"),
    (0x9888, "\
                    PRG0_loc_9888:
PRG0:9888  AD 7A 07      ld  a, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:988B  F0 40         beq PRG0_loc_98CD => TARGET PRG0_loc_98CD"),
    (0x988D, "\
PRG0:988D  C9 01         cmp a, 1
PRG0:988F  D0 09         bne PRG0_loc_989A => TARGET PRG0_loc_989A"),
    (0x9891, "\
PRG0:9891  A5 A5         ld  a, [RAM_loc_00A5 => READ RAM_loc_00A5]
PRG0:9893  49 FF         xor a, 0xFF
PRG0:9895  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:9897  4C A2 98      jmp PRG0_loc_98A2 => TARGET PRG0_loc_98A2"),
    (0x989A, "\
                    PRG0_loc_989A:
PRG0:989A  AE 7A 07      ld  x, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:989D  BD AD 97      ld  a, [PRG0_loc_97AD + x]
PRG0:98A0  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]"),
    (0x98A2, "\
                    PRG0_loc_98A2:
PRG0:98A2  A9 FF         li  a, 0xFF
PRG0:98A4  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x98A7, "\
PRG0:98A7  20 11 A1      jsr PRG0_loc_A111 => TARGET PRG0_loc_A111"),
    (0x98AA, "\
PRG0:98AA  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:98AC  0A            shl a
PRG0:98AD  AA            mov x, a
PRG0:98AE  BC BA 97      ld  y, [PRG0_loc_97BA + x]
PRG0:98B1  BD B9 97      ld  a, [PRG0_loc_97B9 + x]
PRG0:98B4  AA            mov x, a
PRG0:98B5  A9 00         li  a, 0
PRG0:98B7  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0x98BA, "\
PRG0:98BA  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:98BC  0A            shl a
PRG0:98BD  AA            mov x, a
PRG0:98BE  BC CE 97      ld  y, [PRG0_loc_97CE + x]
PRG0:98C1  BD CD 97      ld  a, [PRG0_loc_97CD + x]
PRG0:98C4  AA            mov x, a
PRG0:98C5  A9 01         li  a, 1
PRG0:98C7  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0x98CA, "\
PRG0:98CA  4C 3B 98      jmp PRG0_loc_983B => TARGET PRG0_loc_983B"),
    (0x98CD, "\
                    PRG0_loc_98CD:
PRG0:98CD  A9 00         li  a, 0
PRG0:98CF  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:98D1  4C 71 96      jmp PRG0_loc_9671 => TARGET PRG0_loc_9671"),
    (0x98D4, "\
                    PRG0_loc_98D4:
PRG0:98D4  A9 00         li  a, 0
PRG0:98D6  8D 76 07      st  a, [RAM_loc_0776 => WRITE RAM_loc_0776]
PRG0:98D9  A9 C6         li  a, 0xC6
PRG0:98DB  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:98DD  A9 88         li  a, 0x88
PRG0:98DF  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:98E1  20 EA CD      jsr PRG0_loc_CDEA => TARGET PRG0_loc_CDEA"),
    (0x98E4, "\
PRG0:98E4  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0x98E7, "\
PRG0:98E7  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0x98EA, "\
PRG0:98EA  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x98ED, "\
PRG0:98ED  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x98F0, "\
PRG0:98F0  A9 10         li  a, 0x10
PRG0:98F2  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x98F5, "\
PRG0:98F5  A9 00         li  a, 0
PRG0:98F7  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:98F9  A2 83         li  x, 0x83
PRG0:98FB  A0 B0         li  y, 0xB0
PRG0:98FD  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9900, "\
PRG0:9900  A2 83         li  x, 0x83
PRG0:9902  A0 F3         li  y, 0xF3
PRG0:9904  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9907, "\
PRG0:9907  A9 01         li  a, 1
PRG0:9909  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x990C, "\
PRG0:990C  A0 3C         li  y, 0x3C
PRG0:990E  A2 00         li  x, 0
PRG0:9910  20 4D A1      jsr PRG0_loc_A14D => TARGET PRG0_loc_A14D"),
    (0x9913, "\
PRG0:9913  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x9916, "\
PRG0:9916  A2 54         li  x, 0x54
PRG0:9918  A0 E6         li  y, 0xE6
PRG0:991A  20 00 80      jsr PRG0_loc_8000 => TARGET PRG0_loc_8000"),
    (0x991D, "\
PRG0:991D  A9 01         li  a, 1
PRG0:991F  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x9922, "\
PRG0:9922  A0 B4         li  y, 0xB4
PRG0:9924  A2 00         li  x, 0
PRG0:9926  20 4D A1      jsr PRG0_loc_A14D => TARGET PRG0_loc_A14D"),
    (0x9929, "\
PRG0:9929  A9 FF         li  a, 0xFF
PRG0:992B  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x992E, "\
PRG0:992E  60            rts "),
    (0x992F, "\
                    PRG0_loc_992F:
PRG0:992F  A6 D8         ld  x, [RAM_loc_00D8 => READ RAM_loc_00D8]
PRG0:9931  A5 D5         ld  a, [RAM_loc_00D5 => READ RAM_loc_00D5]
PRG0:9933  F0 09         beq PRG0_loc_993E => TARGET PRG0_loc_993E"),
    (0x9935, "\
PRG0:9935  A5 D8         ld  a, [RAM_loc_00D8 => READ RAM_loc_00D8]
PRG0:9937  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:9939  C6 D5         dec [RAM_loc_00D5 => READ+WRITE RAM_loc_00D5]
PRG0:993B  4C 6B 99      jmp PRG0_loc_996B => TARGET PRG0_loc_996B"),
    (0x993E, "\
                    PRG0_loc_993E:
PRG0:993E  A0 00         li  y, 0
PRG0:9940  B1 D6         ld  a, [[RAM_loc_00D6 => READ RAM_loc_00D6] + y]
PRG0:9942  C9 FF         cmp a, 0xFF
PRG0:9944  F0 2C         beq PRG0_loc_9972 => TARGET PRG0_loc_9972"),
    (0x9946, "\
PRG0:9946  29 10         and a, 0x10
PRG0:9948  F0 15         beq PRG0_loc_995F => TARGET PRG0_loc_995F"),
    (0x994A, "\
PRG0:994A  B1 D6         ld  a, [[RAM_loc_00D6 => READ RAM_loc_00D6] + y]
PRG0:994C  29 EF         and a, 0xEF
PRG0:994E  85 D8         st  a, [RAM_loc_00D8 => WRITE RAM_loc_00D8]
PRG0:9950  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:9952  E6 D6         inc [RAM_loc_00D6 => READ+WRITE RAM_loc_00D6]
PRG0:9954  D0 02         bne PRG0_loc_9958 => TARGET PRG0_loc_9958"),
    (0x9956, "\
PRG0:9956  E6 D7         inc [RAM_loc_00D7 => READ+WRITE RAM_loc_00D7]"),
    (0x9958, "\
                    PRG0_loc_9958:
PRG0:9958  B1 D6         ld  a, [[RAM_loc_00D6 => READ RAM_loc_00D6] + y]
PRG0:995A  85 D5         st  a, [RAM_loc_00D5 => WRITE RAM_loc_00D5]
PRG0:995C  4C 65 99      jmp PRG0_loc_9965 => TARGET PRG0_loc_9965"),
    (0x995F, "\
                    PRG0_loc_995F:
PRG0:995F  B1 D6         ld  a, [[RAM_loc_00D6 => READ RAM_loc_00D6] + y]
PRG0:9961  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:9963  85 D8         st  a, [RAM_loc_00D8 => WRITE RAM_loc_00D8]"),
    (0x9965, "\
                    PRG0_loc_9965:
PRG0:9965  E6 D6         inc [RAM_loc_00D6 => READ+WRITE RAM_loc_00D6]
PRG0:9967  D0 02         bne PRG0_loc_996B => TARGET PRG0_loc_996B"),
    (0x9969, "\
PRG0:9969  E6 D7         inc [RAM_loc_00D7 => READ+WRITE RAM_loc_00D7]"),
    (0x996B, "\
                    PRG0_loc_996B:
PRG0:996B  8A            mov a, x
PRG0:996C  45 1A         xor a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:996E  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:9970  18            clr c
PRG0:9971  60            rts "),
    (0x9972, "\
                    PRG0_loc_9972:
PRG0:9972  38            set c
PRG0:9973  60            rts "),
    (0x9974, "\
                    PRG0_loc_9974:
PRG0:9974  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0x9976, "\
                    PRG0_loc_9976:
PRG0:9976  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9978  F0 FC         beq PRG0_loc_9976 => TARGET PRG0_loc_9976"),
    (0x997A, "\
PRG0:997A  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x997D, "\
PRG0:997D  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:997F  29 EF         and a, 0xEF
PRG0:9981  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:9983  20 E7 9A      jsr PRG0_loc_9AE7 => TARGET PRG0_loc_9AE7"),
    (0x9986, "\
PRG0:9986  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0x9989, "\
PRG0:9989  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0x998C, "\
PRG0:998C  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x998F, "\
PRG0:998F  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x9992, "\
PRG0:9992  A9 00         li  a, 0
PRG0:9994  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x9997, "\
PRG0:9997  A5 FE         ld  a, [RAM_loc_00FE => READ RAM_loc_00FE]
PRG0:9999  0A            shl a
PRG0:999A  A8            mov y, a
PRG0:999B  B9 5B 96      ld  a, [PRG0_loc_965B + y]
PRG0:999E  AA            mov x, a
PRG0:999F  B9 5C 96      ld  a, [PRG0_loc_965C + y]
PRG0:99A2  A8            mov y, a
PRG0:99A3  20 4D FF      jsr PRG0_loc_FF4D => TARGET PRG0_loc_FF4D"),
    (0x99A6, "\
PRG0:99A6  A9 00         li  a, 0
PRG0:99A8  85 13         st  a, [RAM_loc_0013 => WRITE RAM_loc_0013]
PRG0:99AA  85 5B         st  a, [RAM_loc_005B => WRITE RAM_loc_005B]
PRG0:99AC  A5 FE         ld  a, [RAM_loc_00FE => READ RAM_loc_00FE]
PRG0:99AE  C9 07         cmp a, 7
PRG0:99B0  D0 1B         bne PRG0_loc_99CD => TARGET PRG0_loc_99CD"),
    (0x99B2, "\
PRG0:99B2  A9 02         li  a, 2
PRG0:99B4  85 5C         st  a, [RAM_loc_005C => WRITE RAM_loc_005C]
PRG0:99B6  A2 01         li  x, 1
PRG0:99B8  86 59         st  x, [RAM_loc_0059 => WRITE RAM_loc_0059]
PRG0:99BA  A0 08         li  y, 8
PRG0:99BC  84 5A         st  y, [RAM_loc_005A => WRITE RAM_loc_005A]
PRG0:99BE  A9 FF         li  a, 0xFF
PRG0:99C0  85 5B         st  a, [RAM_loc_005B => WRITE RAM_loc_005B]
PRG0:99C2  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0x99C5, "\
PRG0:99C5  A9 01         li  a, 1
PRG0:99C7  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0x99CA, "\
PRG0:99CA  4C 14 9A      jmp PRG0_loc_9A14 => TARGET PRG0_loc_9A14"),
    (0x99CD, "\
                    PRG0_loc_99CD:
PRG0:99CD  C9 08         cmp a, 8
PRG0:99CF  F0 0E         beq PRG0_loc_99DF => TARGET PRG0_loc_99DF"),
    (0x99D1, "\
PRG0:99D1  C9 09         cmp a, 9
PRG0:99D3  D0 3F         bne PRG0_loc_9A14 => TARGET PRG0_loc_9A14"),
    (0x99D5, "\
PRG0:99D5  A9 54         li  a, 0x54
PRG0:99D7  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:99D9  48            psh a
PRG0:99DA  A9 96         li  a, 0x96
PRG0:99DC  4C E6 99      jmp PRG0_loc_99E6 => TARGET PRG0_loc_99E6"),
    (0x99DF, "\
                    PRG0_loc_99DF:
PRG0:99DF  A9 47         li  a, 0x47
PRG0:99E1  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:99E3  48            psh a
PRG0:99E4  A9 96         li  a, 0x96"),
    (0x99E6, "\
                    PRG0_loc_99E6:
PRG0:99E6  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:99E8  48            psh a
PRG0:99E9  20 FB 9A      jsr PRG0_loc_9AFB => TARGET PRG0_loc_9AFB"),
    (0x99EC, "\
PRG0:99EC  68            pul a
PRG0:99ED  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:99EF  68            pul a
PRG0:99F0  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:99F2  A2 00         li  x, 0
PRG0:99F4  A0 00         li  y, 0"),
    (0x99F6, "\
                    PRG0_loc_99F6:
PRG0:99F6  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:99F8  C9 FF         cmp a, 0xFF
PRG0:99FA  F0 18         beq PRG0_loc_9A14 => TARGET PRG0_loc_9A14"),
    (0x99FC, "\
PRG0:99FC  9D 80 07      st  a, [RAM_loc_0780 + x]
PRG0:99FF  C9 A2         cmp a, 0xA2
PRG0:9A01  D0 05         bne PRG0_loc_9A08 => TARGET PRG0_loc_9A08"),
    (0x9A03, "\
PRG0:9A03  A9 02         li  a, 2
PRG0:9A05  4C 0A 9A      jmp PRG0_loc_9A0A => TARGET PRG0_loc_9A0A"),
    (0x9A08, "\
                    PRG0_loc_9A08:
PRG0:9A08  A9 00         li  a, 0"),
    (0x9A0A, "\
                    PRG0_loc_9A0A:
PRG0:9A0A  9D D0 07      st  a, [RAM_loc_07D0 => WRITE RAM_loc_07D0 + x]
PRG0:9A0D  C8            inc y
PRG0:9A0E  C8            inc y
PRG0:9A0F  C8            inc y
PRG0:9A10  E8            inc x
PRG0:9A11  4C F6 99      jmp PRG0_loc_99F6 => TARGET PRG0_loc_99F6"),
    (0x9A14, "\
                    PRG0_loc_9A14:
PRG0:9A14  A9 00         li  a, 0
PRG0:9A16  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:9A18  A9 01         li  a, 1
PRG0:9A1A  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x9A1D, "\
                    PRG0_loc_9A1D:
PRG0:9A1D  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0x9A1F, "\
                    PRG0_loc_9A1F:
PRG0:9A1F  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9A21  F0 FC         beq PRG0_loc_9A1F => TARGET PRG0_loc_9A1F"),
    (0x9A23, "\
PRG0:9A23  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9A25  29 01         and a, 1
PRG0:9A27  F0 0E         beq PRG0_loc_9A37 => TARGET PRG0_loc_9A37"),
    (0x9A29, "\
PRG0:9A29  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0x9A2C, "\
PRG0:9A2C  A5 19         ld  a, [RAM_loc_0019 => READ RAM_loc_0019]
PRG0:9A2E  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:9A30  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:9A32  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:9A34  4C 42 9A      jmp PRG0_loc_9A42 => TARGET PRG0_loc_9A42"),
    (0x9A37, "\
                    PRG0_loc_9A37:
PRG0:9A37  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0x9A3A, "\
PRG0:9A3A  A5 18         ld  a, [RAM_loc_0018 => READ RAM_loc_0018]
PRG0:9A3C  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:9A3E  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:9A40  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]"),
    (0x9A42, "\
                    PRG0_loc_9A42:
PRG0:9A42  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:9A44  29 20         and a, 0x20
PRG0:9A46  F0 15         beq PRG0_loc_9A5D => TARGET PRG0_loc_9A5D"),
    (0x9A48, "\
PRG0:9A48  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:9A4A  29 20         and a, 0x20
PRG0:9A4C  F0 0F         beq PRG0_loc_9A5D => TARGET PRG0_loc_9A5D"),
    (0x9A4E, "\
PRG0:9A4E  E6 FE         inc [RAM_loc_00FE => READ+WRITE RAM_loc_00FE]
PRG0:9A50  A5 FE         ld  a, [RAM_loc_00FE => READ RAM_loc_00FE]
PRG0:9A52  C9 0B         cmp a, 11
PRG0:9A54  90 04         bcc PRG0_loc_9A5A => TARGET PRG0_loc_9A5A"),
    (0x9A56, "\
PRG0:9A56  A9 00         li  a, 0
PRG0:9A58  85 FE         st  a, [RAM_loc_00FE => WRITE RAM_loc_00FE]"),
    (0x9A5A, "\
                    PRG0_loc_9A5A:
PRG0:9A5A  4C 74 99      jmp PRG0_loc_9974 => TARGET PRG0_loc_9974"),
    (0x9A5D, "\
                    PRG0_loc_9A5D:
PRG0:9A5D  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:9A5F  29 10         and a, 0x10
PRG0:9A61  F0 0C         beq PRG0_loc_9A6F => TARGET PRG0_loc_9A6F"),
    (0x9A63, "\
PRG0:9A63  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:9A65  29 10         and a, 0x10
PRG0:9A67  F0 06         beq PRG0_loc_9A6F => TARGET PRG0_loc_9A6F"),
    (0x9A69, "\
PRG0:9A69  A9 FF         li  a, 0xFF
PRG0:9A6B  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x9A6E, "\
PRG0:9A6E  60            rts "),
    (0x9A6F, "\
                    PRG0_loc_9A6F:
PRG0:9A6F  A5 FE         ld  a, [RAM_loc_00FE => READ RAM_loc_00FE]
PRG0:9A71  C9 07         cmp a, 7
PRG0:9A73  D0 03         bne PRG0_loc_9A78 => TARGET PRG0_loc_9A78"),
    (0x9A75, "\
PRG0:9A75  20 1D A9      jsr PRG0_loc_A91D => TARGET PRG0_loc_A91D"),
    (0x9A78, "\
                    PRG0_loc_9A78:
PRG0:9A78  A5 FE         ld  a, [RAM_loc_00FE => READ RAM_loc_00FE]
PRG0:9A7A  C9 08         cmp a, 8
PRG0:9A7C  F0 09         beq PRG0_loc_9A87 => TARGET PRG0_loc_9A87"),
    (0x9A7E, "\
PRG0:9A7E  C9 09         cmp a, 9
PRG0:9A80  D0 62         bne PRG0_loc_9AE4 => TARGET PRG0_loc_9AE4"),
    (0x9A82, "\
PRG0:9A82  A9 02         li  a, 2
PRG0:9A84  4C 89 9A      jmp PRG0_loc_9A89 => TARGET PRG0_loc_9A89"),
    (0x9A87, "\
                    PRG0_loc_9A87:
PRG0:9A87  A9 04         li  a, 4"),
    (0x9A89, "\
                    PRG0_loc_9A89:
PRG0:9A89  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:9A8B  A0 D8         li  y, 0xD8
PRG0:9A8D  A2 00         li  x, 0"),
    (0x9A8F, "\
                    PRG0_loc_9A8F:
PRG0:9A8F  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:9A92  C9 87         cmp a, 0x87
PRG0:9A94  90 18         bcc PRG0_loc_9AAE => TARGET PRG0_loc_9AAE"),
    (0x9A96, "\
PRG0:9A96  C9 A2         cmp a, 0xA2
PRG0:9A98  90 1B         bcc PRG0_loc_9AB5 => TARGET PRG0_loc_9AB5"),
    (0x9A9A, "\
PRG0:9A9A  C9 A8         cmp a, 0xA8
PRG0:9A9C  90 10         bcc PRG0_loc_9AAE => TARGET PRG0_loc_9AAE"),
    (0x9A9E, "\
PRG0:9A9E  8A            mov a, x
PRG0:9A9F  29 03         and a, 3
PRG0:9AA1  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:9AA3  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9AA5  29 03         and a, 3
PRG0:9AA7  C5 06         cmp a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:9AA9  D0 2F         bne PRG0_loc_9ADA => TARGET PRG0_loc_9ADA"),
    (0x9AAB, "\
PRG0:9AAB  4C B5 9A      jmp PRG0_loc_9AB5 => TARGET PRG0_loc_9AB5"),
    (0x9AAE, "\
                    PRG0_loc_9AAE:
PRG0:9AAE  8A            mov a, x
PRG0:9AAF  45 13         xor a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9AB1  29 01         and a, 1
PRG0:9AB3  D0 25         bne PRG0_loc_9ADA => TARGET PRG0_loc_9ADA"),
    (0x9AB5, "\
                    PRG0_loc_9AB5:
PRG0:9AB5  FE D0 07      inc [RAM_loc_07D0 + x]
PRG0:9AB8  BD D0 07      ld  a, [RAM_loc_07D0 + x]
PRG0:9ABB  29 0C         and a, 12
PRG0:9ABD  4A            shr a
PRG0:9ABE  4A            shr a
PRG0:9ABF  C9 03         cmp a, 3
PRG0:9AC1  D0 02         bne PRG0_loc_9AC5 => TARGET PRG0_loc_9AC5"),
    (0x9AC3, "\
PRG0:9AC3  A9 01         li  a, 1"),
    (0x9AC5, "\
                    PRG0_loc_9AC5:
PRG0:9AC5  18            clr c
PRG0:9AC6  7D 80 07      adc a, [RAM_loc_0780 + x]
PRG0:9AC9  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:9ACB  AA            mov x, a
PRG0:9ACC  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:9ACF  99 01 02      st  a, [RAM_loc_0201 + y]
PRG0:9AD2  18            clr c
PRG0:9AD3  69 02         adc a, 2
PRG0:9AD5  99 05 02      st  a, [RAM_loc_0205 + y]
PRG0:9AD8  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]"),
    (0x9ADA, "\
                    PRG0_loc_9ADA:
PRG0:9ADA  98            mov a, y
PRG0:9ADB  38            set c
PRG0:9ADC  E9 08         sbc a, 8
PRG0:9ADE  A8            mov y, a
PRG0:9ADF  E8            inc x
PRG0:9AE0  E4 0B         cmp x, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:9AE2  90 AB         bcc PRG0_loc_9A8F => TARGET PRG0_loc_9A8F"),
    (0x9AE4, "\
                    PRG0_loc_9AE4:
PRG0:9AE4  4C 1D 9A      jmp PRG0_loc_9A1D => TARGET PRG0_loc_9A1D"),
    (0x9AE7, "\
                    PRG0_loc_9AE7:
PRG0:9AE7  A9 06         li  a, 6
PRG0:9AE9  85 1E         st  a, [RAM_loc_001E => WRITE RAM_loc_001E]
PRG0:9AEB  A9 FF         li  a, 0xFF
PRG0:9AED  8D 76 07      st  a, [RAM_loc_0776 => WRITE RAM_loc_0776]
PRG0:9AF0  A9 97         li  a, 0x97
PRG0:9AF2  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:9AF4  A9 88         li  a, 0x88
PRG0:9AF6  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:9AF8  4C EA CD      jmp PRG0_loc_CDEA => TARGET PRG0_loc_CDEA"),
    (0x9AFB, "\
                    PRG0_loc_9AFB:
PRG0:9AFB  A9 D8         li  a, 0xD8
PRG0:9AFD  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:9AFF  A0 00         li  y, 0"),
    (0x9B01, "\
                    PRG0_loc_9B01:
PRG0:9B01  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:9B03  C9 FF         cmp a, 0xFF
PRG0:9B05  F0 41         beq PRG0_loc_9B48 => TARGET PRG0_loc_9B48"),
    (0x9B07, "\
PRG0:9B07  48            psh a
PRG0:9B08  C8            inc y
PRG0:9B09  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:9B0B  48            psh a
PRG0:9B0C  C8            inc y
PRG0:9B0D  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:9B0F  48            psh a
PRG0:9B10  C8            inc y
PRG0:9B11  84 09         st  y, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:9B13  A4 08         ld  y, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:9B15  68            pul a
PRG0:9B16  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:9B19  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:9B1C  68            pul a
PRG0:9B1D  99 03 02      st  a, [RAM_loc_0203 + y]
PRG0:9B20  18            clr c
PRG0:9B21  69 08         adc a, 8
PRG0:9B23  99 07 02      st  a, [RAM_loc_0207 + y]
PRG0:9B26  68            pul a
PRG0:9B27  AA            mov x, a
PRG0:9B28  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:9B2B  99 01 02      st  a, [RAM_loc_0201 + y]
PRG0:9B2E  18            clr c
PRG0:9B2F  69 02         adc a, 2
PRG0:9B31  99 05 02      st  a, [RAM_loc_0205 + y]
PRG0:9B34  BD D6 87      ld  a, [PRG0_loc_87D6 + x]
PRG0:9B37  99 02 02      st  a, [RAM_loc_0202 + y]
PRG0:9B3A  99 06 02      st  a, [RAM_loc_0206 + y]
PRG0:9B3D  98            mov a, y
PRG0:9B3E  38            set c
PRG0:9B3F  E9 08         sbc a, 8
PRG0:9B41  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:9B43  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:9B45  4C 01 9B      jmp PRG0_loc_9B01 => TARGET PRG0_loc_9B01"),
    (0x9B48, "\
                    PRG0_loc_9B48:
PRG0:9B48  60            rts "),
    (0x9B49, "\
                    PRG0_loc_9B49:
PRG0:9B49  20 85 A5      jsr PRG0_loc_A585 => TARGET PRG0_loc_A585"),
    (0x9B4C, "\
PRG0:9B4C  20 74 99      jsr PRG0_loc_9974 => TARGET PRG0_loc_9974"),
    (0x9B4F, "\
PRG0:9B4F  A9 03         li  a, 3
PRG0:9B51  85 C9         st  a, [RAM_loc_00C9 => WRITE RAM_loc_00C9]
PRG0:9B53  A9 01         li  a, 1
PRG0:9B55  85 2A         st  a, [RAM_loc_002A => WRITE RAM_loc_002A]
PRG0:9B57  85 2B         st  a, [RAM_loc_002B => WRITE RAM_loc_002B]
PRG0:9B59  A9 05         li  a, 5
PRG0:9B5B  85 2C         st  a, [RAM_loc_002C => WRITE RAM_loc_002C]
PRG0:9B5D  85 2D         st  a, [RAM_loc_002D => WRITE RAM_loc_002D]
PRG0:9B5F  A9 00         li  a, 0
PRG0:9B61  85 C6         st  a, [RAM_loc_00C6 => WRITE RAM_loc_00C6]
PRG0:9B63  85 C7         st  a, [RAM_loc_00C7 => WRITE RAM_loc_00C7]
PRG0:9B65  85 29         st  a, [RAM_loc_0029 => WRITE RAM_loc_0029]"),
    (0x9B67, "\
                    PRG0_loc_9B67:
PRG0:9B67  A9 00         li  a, 0
PRG0:9B69  85 C4         st  a, [RAM_loc_00C4 => WRITE RAM_loc_00C4]
PRG0:9B6B  85 C5         st  a, [RAM_loc_00C5 => WRITE RAM_loc_00C5]
PRG0:9B6D  85 16         st  a, [RAM_loc_0016 => WRITE RAM_loc_0016]
PRG0:9B6F  85 17         st  a, [RAM_loc_0017 => WRITE RAM_loc_0017]
PRG0:9B71  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:9B73  8D 71 07      st  a, [RAM_loc_0771 => WRITE RAM_loc_0771]
PRG0:9B76  8D 72 07      st  a, [RAM_loc_0772 => WRITE RAM_loc_0772]
PRG0:9B79  85 2E         st  a, [RAM_loc_002E => WRITE RAM_loc_002E]
PRG0:9B7B  85 2F         st  a, [RAM_loc_002F => WRITE RAM_loc_002F]
PRG0:9B7D  85 30         st  a, [RAM_loc_0030 => WRITE RAM_loc_0030]
PRG0:9B7F  85 31         st  a, [RAM_loc_0031 => WRITE RAM_loc_0031]
PRG0:9B81  85 32         st  a, [RAM_loc_0032 => WRITE RAM_loc_0032]
PRG0:9B83  85 33         st  a, [RAM_loc_0033 => WRITE RAM_loc_0033]
PRG0:9B85  85 34         st  a, [RAM_loc_0034 => WRITE RAM_loc_0034]
PRG0:9B87  85 36         st  a, [RAM_loc_0036 => WRITE RAM_loc_0036]
PRG0:9B89  85 37         st  a, [RAM_loc_0037 => WRITE RAM_loc_0037]
PRG0:9B8B  85 38         st  a, [RAM_loc_0038 => WRITE RAM_loc_0038]
PRG0:9B8D  85 39         st  a, [RAM_loc_0039 => WRITE RAM_loc_0039]
PRG0:9B8F  85 3A         st  a, [RAM_loc_003A => WRITE RAM_loc_003A]
PRG0:9B91  85 3B         st  a, [RAM_loc_003B => WRITE RAM_loc_003B]
PRG0:9B93  85 3C         st  a, [RAM_loc_003C => WRITE RAM_loc_003C]"),
    (0x9B95, "\
                    PRG0_loc_9B95:
PRG0:9B95  A9 01         li  a, 1
PRG0:9B97  85 46         st  a, [RAM_loc_0046 => WRITE RAM_loc_0046]
PRG0:9B99  A9 02         li  a, 2
PRG0:9B9B  85 45         st  a, [RAM_loc_0045 => WRITE RAM_loc_0045]"),
    (0x9B9D, "\
                    PRG0_loc_9B9D:
PRG0:9B9D  20 7F A2      jsr PRG0_loc_A27F => TARGET PRG0_loc_A27F"),
    (0x9BA0, "\
PRG0:9BA0  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9BA2  A9 01         li  a, 1
PRG0:9BA4  95 C6         st  a, [RAM_loc_00C6 + x]
PRG0:9BA6  B0 23         bcs PRG0_loc_9BCB => TARGET PRG0_loc_9BCB"),
    (0x9BA8, "\
PRG0:9BA8  A9 00         li  a, 0
PRG0:9BAA  95 C4         st  a, [RAM_loc_00C4 + x]
PRG0:9BAC  20 EC 9E      jsr PRG0_loc_9EEC => TARGET PRG0_loc_9EEC"),
    (0x9BAF, "\
PRG0:9BAF  20 6F 9E      jsr PRG0_loc_9E6F => TARGET PRG0_loc_9E6F"),
    (0x9BB2, "\
PRG0:9BB2  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9BB4  A9 64         li  a, 0x64
PRG0:9BB6  D5 2A         cmp a, [RAM_loc_002A + x]
PRG0:9BB8  F0 07         beq PRG0_loc_9BC1 => TARGET PRG0_loc_9BC1"),
    (0x9BBA, "\
PRG0:9BBA  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9BBC  F6 2A         inc [RAM_loc_002A + x]
PRG0:9BBE  4C 9D 9B      jmp PRG0_loc_9B9D => TARGET PRG0_loc_9B9D"),
    (0x9BC1, "\
                    PRG0_loc_9BC1:
PRG0:9BC1  A9 FF         li  a, 0xFF
PRG0:9BC3  95 2A         st  a, [RAM_loc_002A + x]
PRG0:9BC5  20 EA 9C      jsr PRG0_loc_9CEA => TARGET PRG0_loc_9CEA"),
    (0x9BC8, "\
PRG0:9BC8  4C E0 9B      jmp PRG0_loc_9BE0 => TARGET PRG0_loc_9BE0"),
    (0x9BCB, "\
                    PRG0_loc_9BCB:
PRG0:9BCB  A5 15         ld  a, [RAM_loc_0015 => READ RAM_loc_0015]
PRG0:9BCD  C9 A7         cmp a, 0xA7
PRG0:9BCF  D0 08         bne PRG0_loc_9BD9 => TARGET PRG0_loc_9BD9"),
    (0x9BD1, "\
PRG0:9BD1  A9 05         li  a, 5
PRG0:9BD3  8D 7F 05      st  a, [RAM_loc_057F => WRITE RAM_loc_057F]
PRG0:9BD6  4C 7B 96      jmp PRG0_loc_967B => TARGET PRG0_loc_967B"),
    (0x9BD9, "\
                    PRG0_loc_9BD9:
PRG0:9BD9  B5 2C         ld  a, [RAM_loc_002C + x]
PRG0:9BDB  D0 03         bne PRG0_loc_9BE0 => TARGET PRG0_loc_9BE0"),
    (0x9BDD, "\
PRG0:9BDD  20 BD A1      jsr PRG0_loc_A1BD => TARGET PRG0_loc_A1BD"),
    (0x9BE0, "\
                    PRG0_loc_9BE0:
PRG0:9BE0  20 D2 9C      jsr PRG0_loc_9CD2 => TARGET PRG0_loc_9CD2"),
    (0x9BE3, "\
PRG0:9BE3  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9BE5  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:9BE7  C9 FF         cmp a, 0xFF
PRG0:9BE9  D0 0B         bne PRG0_loc_9BF6 => TARGET PRG0_loc_9BF6"),
    (0x9BEB, "\
PRG0:9BEB  20 D2 9C      jsr PRG0_loc_9CD2 => TARGET PRG0_loc_9CD2"),
    (0x9BEE, "\
PRG0:9BEE  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9BF0  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:9BF2  C9 FF         cmp a, 0xFF
PRG0:9BF4  F0 07         beq PRG0_loc_9BFD => TARGET PRG0_loc_9BFD"),
    (0x9BF6, "\
                    PRG0_loc_9BF6:
PRG0:9BF6  B5 2C         ld  a, [RAM_loc_002C + x]
PRG0:9BF8  F0 03         beq PRG0_loc_9BFD => TARGET PRG0_loc_9BFD"),
    (0x9BFA, "\
PRG0:9BFA  4C 95 9B      jmp PRG0_loc_9B95 => TARGET PRG0_loc_9B95"),
    (0x9BFD, "\
                    PRG0_loc_9BFD:
PRG0:9BFD  A5 C9         ld  a, [RAM_loc_00C9 => READ RAM_loc_00C9]
PRG0:9BFF  F0 17         beq PRG0_loc_9C18 => TARGET PRG0_loc_9C18"),
    (0x9C01, "\
PRG0:9C01  A5 2A         ld  a, [RAM_loc_002A => READ RAM_loc_002A]
PRG0:9C03  C9 FF         cmp a, 0xFF
PRG0:9C05  D0 20         bne PRG0_loc_9C27 => TARGET PRG0_loc_9C27"),
    (0x9C07, "\
PRG0:9C07  A5 28         ld  a, [RAM_loc_0028 => READ RAM_loc_0028]
PRG0:9C09  F0 06         beq PRG0_loc_9C11 => TARGET PRG0_loc_9C11"),
    (0x9C0B, "\
PRG0:9C0B  A5 2B         ld  a, [RAM_loc_002B => READ RAM_loc_002B]
PRG0:9C0D  C9 FF         cmp a, 0xFF
PRG0:9C0F  D0 16         bne PRG0_loc_9C27 => TARGET PRG0_loc_9C27"),
    (0x9C11, "\
                    PRG0_loc_9C11:
PRG0:9C11  A9 A9         li  a, 0xA9
PRG0:9C13  85 FF         st  a, [RAM_loc_00FF => WRITE RAM_loc_00FF]
PRG0:9C15  4C 71 96      jmp PRG0_loc_9671 => TARGET PRG0_loc_9671"),
    (0x9C18, "\
                    PRG0_loc_9C18:
PRG0:9C18  A5 2A         ld  a, [RAM_loc_002A => READ RAM_loc_002A]
PRG0:9C1A  C9 FF         cmp a, 0xFF
PRG0:9C1C  F0 F3         beq PRG0_loc_9C11 => TARGET PRG0_loc_9C11"),
    (0x9C1E, "\
PRG0:9C1E  A5 2B         ld  a, [RAM_loc_002B => READ RAM_loc_002B]
PRG0:9C20  C9 FF         cmp a, 0xFF
PRG0:9C22  F0 ED         beq PRG0_loc_9C11 => TARGET PRG0_loc_9C11"),
    (0x9C24, "\
PRG0:9C24  4C 71 96      jmp PRG0_loc_9671 => TARGET PRG0_loc_9671"),
    (0x9C27, "\
                    PRG0_loc_9C27:
PRG0:9C27  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x9C2A, "\
PRG0:9C2A  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x9C2D, "\
PRG0:9C2D  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x9C30, "\
PRG0:9C30  A2 83         li  x, 0x83
PRG0:9C32  A0 6E         li  y, 0x6E
PRG0:9C34  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9C37, "\
PRG0:9C37  A2 83         li  x, 0x83
PRG0:9C39  A0 79         li  y, 0x79
PRG0:9C3B  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9C3E, "\
PRG0:9C3E  A9 23         li  a, 0x23
PRG0:9C40  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:9C43  A9 DA         li  a, 0xDA
PRG0:9C45  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:9C48  A9 44         li  a, 0x44
PRG0:9C4A  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:9C4D  A9 FF         li  a, 0xFF
PRG0:9C4F  85 C8         st  a, [RAM_loc_00C8 => WRITE RAM_loc_00C8]
PRG0:9C51  A9 21         li  a, 0x21
PRG0:9C53  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x9C56, "\
                    PRG0_loc_9C56:
PRG0:9C56  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0x9C59, "\
PRG0:9C59  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0x9C5C, "\
PRG0:9C5C  A5 18         ld  a, [RAM_loc_0018 => READ RAM_loc_0018]
PRG0:9C5E  29 20         and a, 0x20
PRG0:9C60  F0 09         beq PRG0_loc_9C6B => TARGET PRG0_loc_9C6B"),
    (0x9C62, "\
PRG0:9C62  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:9C64  29 20         and a, 0x20
PRG0:9C66  F0 03         beq PRG0_loc_9C6B => TARGET PRG0_loc_9C6B"),
    (0x9C68, "\
PRG0:9C68  4C 77 9C      jmp PRG0_loc_9C77 => TARGET PRG0_loc_9C77"),
    (0x9C6B, "\
                    PRG0_loc_9C6B:
PRG0:9C6B  A5 19         ld  a, [RAM_loc_0019 => READ RAM_loc_0019]
PRG0:9C6D  29 20         and a, 0x20
PRG0:9C6F  F0 0F         beq PRG0_loc_9C80 => TARGET PRG0_loc_9C80"),
    (0x9C71, "\
PRG0:9C71  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:9C73  29 20         and a, 0x20
PRG0:9C75  F0 09         beq PRG0_loc_9C80 => TARGET PRG0_loc_9C80"),
    (0x9C77, "\
                    PRG0_loc_9C77:
PRG0:9C77  A5 C8         ld  a, [RAM_loc_00C8 => READ RAM_loc_00C8]
PRG0:9C79  49 FF         xor a, 0xFF
PRG0:9C7B  85 C8         st  a, [RAM_loc_00C8 => WRITE RAM_loc_00C8]
PRG0:9C7D  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x9C80, "\
                    PRG0_loc_9C80:
PRG0:9C80  A5 18         ld  a, [RAM_loc_0018 => READ RAM_loc_0018]
PRG0:9C82  29 10         and a, 0x10
PRG0:9C84  F0 09         beq PRG0_loc_9C8F => TARGET PRG0_loc_9C8F"),
    (0x9C86, "\
PRG0:9C86  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:9C88  29 10         and a, 0x10
PRG0:9C8A  F0 03         beq PRG0_loc_9C8F => TARGET PRG0_loc_9C8F"),
    (0x9C8C, "\
PRG0:9C8C  4C 9B 9C      jmp PRG0_loc_9C9B => TARGET PRG0_loc_9C9B"),
    (0x9C8F, "\
                    PRG0_loc_9C8F:
PRG0:9C8F  A5 19         ld  a, [RAM_loc_0019 => READ RAM_loc_0019]
PRG0:9C91  29 10         and a, 0x10
PRG0:9C93  F0 C1         beq PRG0_loc_9C56 => TARGET PRG0_loc_9C56"),
    (0x9C95, "\
PRG0:9C95  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:9C97  29 10         and a, 0x10
PRG0:9C99  F0 BB         beq PRG0_loc_9C56 => TARGET PRG0_loc_9C56"),
    (0x9C9B, "\
                    PRG0_loc_9C9B:
PRG0:9C9B  A9 FF         li  a, 0xFF
PRG0:9C9D  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x9CA0, "\
PRG0:9CA0  A5 C8         ld  a, [RAM_loc_00C8 => READ RAM_loc_00C8]
PRG0:9CA2  D0 03         bne PRG0_loc_9CA7 => TARGET PRG0_loc_9CA7"),
    (0x9CA4, "\
PRG0:9CA4  4C 71 96      jmp PRG0_loc_9671 => TARGET PRG0_loc_9671"),
    (0x9CA7, "\
                    PRG0_loc_9CA7:
PRG0:9CA7  A9 00         li  a, 0
PRG0:9CA9  85 29         st  a, [RAM_loc_0029 => WRITE RAM_loc_0029]
PRG0:9CAB  A5 2A         ld  a, [RAM_loc_002A => READ RAM_loc_002A]
PRG0:9CAD  C9 FF         cmp a, 0xFF
PRG0:9CAF  D0 09         bne PRG0_loc_9CBA => TARGET PRG0_loc_9CBA"),
    (0x9CB1, "\
PRG0:9CB1  A9 01         li  a, 1
PRG0:9CB3  85 29         st  a, [RAM_loc_0029 => WRITE RAM_loc_0029]
PRG0:9CB5  A9 00         li  a, 0
PRG0:9CB7  4C BC 9C      jmp PRG0_loc_9CBC => TARGET PRG0_loc_9CBC"),
    (0x9CBA, "\
                    PRG0_loc_9CBA:
PRG0:9CBA  A9 05         li  a, 5"),
    (0x9CBC, "\
                    PRG0_loc_9CBC:
PRG0:9CBC  85 2C         st  a, [RAM_loc_002C => WRITE RAM_loc_002C]
PRG0:9CBE  A5 2B         ld  a, [RAM_loc_002B => READ RAM_loc_002B]
PRG0:9CC0  C9 FF         cmp a, 0xFF
PRG0:9CC2  D0 05         bne PRG0_loc_9CC9 => TARGET PRG0_loc_9CC9"),
    (0x9CC4, "\
PRG0:9CC4  A9 00         li  a, 0
PRG0:9CC6  4C CB 9C      jmp PRG0_loc_9CCB => TARGET PRG0_loc_9CCB"),
    (0x9CC9, "\
                    PRG0_loc_9CC9:
PRG0:9CC9  A9 05         li  a, 5"),
    (0x9CCB, "\
                    PRG0_loc_9CCB:
PRG0:9CCB  85 2D         st  a, [RAM_loc_002D => WRITE RAM_loc_002D]
PRG0:9CCD  C6 C9         dec [RAM_loc_00C9 => READ+WRITE RAM_loc_00C9]
PRG0:9CCF  4C 67 9B      jmp PRG0_loc_9B67 => TARGET PRG0_loc_9B67"),
    (0x9CD2, "\
                    PRG0_loc_9CD2:
PRG0:9CD2  A5 28         ld  a, [RAM_loc_0028 => READ RAM_loc_0028]
PRG0:9CD4  F0 13         beq PRG0_loc_9CE9 => TARGET PRG0_loc_9CE9"),
    (0x9CD6, "\
PRG0:9CD6  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9CD8  C9 00         cmp a, 0
PRG0:9CDA  F0 05         beq PRG0_loc_9CE1 => TARGET PRG0_loc_9CE1"),
    (0x9CDC, "\
PRG0:9CDC  A2 00         li  x, 0
PRG0:9CDE  4C E3 9C      jmp PRG0_loc_9CE3 => TARGET PRG0_loc_9CE3"),
    (0x9CE1, "\
                    PRG0_loc_9CE1:
PRG0:9CE1  A2 01         li  x, 1"),
    (0x9CE3, "\
                    PRG0_loc_9CE3:
PRG0:9CE3  B5 2C         ld  a, [RAM_loc_002C + x]
PRG0:9CE5  F0 02         beq PRG0_loc_9CE9 => TARGET PRG0_loc_9CE9"),
    (0x9CE7, "\
PRG0:9CE7  86 29         st  x, [RAM_loc_0029 => WRITE RAM_loc_0029]"),
    (0x9CE9, "\
                    PRG0_loc_9CE9:
PRG0:9CE9  60            rts "),
    (0x9CEA, "\
                    PRG0_loc_9CEA:
PRG0:9CEA  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x9CED, "\
PRG0:9CED  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0x9CF0, "\
PRG0:9CF0  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x9CF3, "\
PRG0:9CF3  20 A8 D1      jsr PRG0_loc_D1A8 => TARGET PRG0_loc_D1A8"),
    (0x9CF6, "\
PRG0:9CF6  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x9CF9, "\
PRG0:9CF9  20 E2 D1      jsr PRG0_loc_D1E2 => TARGET PRG0_loc_D1E2"),
    (0x9CFC, "\
PRG0:9CFC  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0x9CFF, "\
PRG0:9CFF  A9 00         li  a, 0
PRG0:9D01  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x9D04, "\
PRG0:9D04  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:9D06  29 EF         and a, 0xEF
PRG0:9D08  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:9D0A  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:9D0D  20 BE CE      jsr PRG0_loc_CEBE => TARGET PRG0_loc_CEBE"),
    (0x9D10, "\
PRG0:9D10  A2 83         li  x, 0x83
PRG0:9D12  A0 7F         li  y, 0x7F
PRG0:9D14  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9D17, "\
PRG0:9D17  A2 83         li  x, 0x83
PRG0:9D19  A0 94         li  y, 0x94
PRG0:9D1B  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9D1E, "\
PRG0:9D1E  A2 83         li  x, 0x83
PRG0:9D20  A0 9E         li  y, 0x9E
PRG0:9D22  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9D25, "\
PRG0:9D25  A2 83         li  x, 0x83
PRG0:9D27  A0 08         li  y, 8
PRG0:9D29  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9D2C, "\
PRG0:9D2C  A2 2E         li  x, 0x2E
PRG0:9D2E  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9D30  F0 02         beq PRG0_loc_9D34 => TARGET PRG0_loc_9D34"),
    (0x9D32, "\
PRG0:9D32  A2 36         li  x, 0x36"),
    (0x9D34, "\
                    PRG0_loc_9D34:
PRG0:9D34  20 66 CF      jsr PRG0_loc_CF66 => TARGET PRG0_loc_CF66"),
    (0x9D37, "\
PRG0:9D37  A0 07         li  y, 7
PRG0:9D39  A2 61         li  x, 0x61
PRG0:9D3B  20 C7 D0      jsr PRG0_loc_D0C7 => TARGET PRG0_loc_D0C7"),
    (0x9D3E, "\
PRG0:9D3E  A2 61         li  x, 0x61
PRG0:9D40  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:9D43  A9 22         li  a, 0x22
PRG0:9D45  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:9D48  A9 53         li  a, 0x53
PRG0:9D4A  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:9D4D  A0 07         li  y, 7
PRG0:9D4F  20 4D D0      jsr PRG0_loc_D04D => TARGET PRG0_loc_D04D"),
    (0x9D52, "\
PRG0:9D52  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0x9D54, "\
                    PRG0_loc_9D54:
PRG0:9D54  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9D56  F0 FC         beq PRG0_loc_9D54 => TARGET PRG0_loc_9D54"),
    (0x9D58, "\
PRG0:9D58  20 E7 9A      jsr PRG0_loc_9AE7 => TARGET PRG0_loc_9AE7"),
    (0x9D5B, "\
PRG0:9D5B  20 A6 A5      jsr PRG0_loc_A5A6 => TARGET PRG0_loc_A5A6"),
    (0x9D5E, "\
PRG0:9D5E  A9 00         li  a, 0
PRG0:9D60  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:9D62  A9 01         li  a, 1
PRG0:9D64  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x9D67, "\
PRG0:9D67  20 D1 A0      jsr PRG0_loc_A0D1 => TARGET PRG0_loc_A0D1"),
    (0x9D6A, "\
PRG0:9D6A  A9 FF         li  a, 0xFF
PRG0:9D6C  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x9D6F, "\
PRG0:9D6F  60            rts "),
    (0x9D70, "\
PRG0:9D70 [255 unexplored byte(s)]
PRG0:9D70 00 00 6E 00 C9 03 24 07 7F 0A DA 0D 35 11 90 14
PRG0:9D80 EB 17 46 1B A1 1E FC 21 57 25 B2 28 0D 2C 68 2F
PRG0:9D90 C3 32 1E 36 79 39 D4 3C 2F 40 8A 43 E5 46 40 4A
PRG0:9DA0 9B 4D F6 50 51 54 AC 57 07 5B 62 5E BD 61 18 65
PRG0:9DB0 73 68 CE 6B 29 6F 84 72 DF 75 3A 79 7C C8 D7 CB
PRG0:9DC0 32 CF 8D D2 E8 D5 43 D9 9E DC F9 DF 54 E3 AF E6
PRG0:9DD0 0A EA 65 ED C0 F0 00 00 D9 88 EC 88 FF 88 12 89
PRG0:9DE0 25 89 38 89 4B 89 5E 89 71 89 84 89 97 89 AA 89
          ..."),
    (0x9E6F, "\
                    PRG0_loc_9E6F:
PRG0:9E6F  A9 00         li  a, 0
PRG0:9E71  8D 76 07      st  a, [RAM_loc_0776 => WRITE RAM_loc_0776]
PRG0:9E74  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0x9E77, "\
PRG0:9E77  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0x9E7A, "\
PRG0:9E7A  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0x9E7D, "\
PRG0:9E7D  20 A8 D1      jsr PRG0_loc_D1A8 => TARGET PRG0_loc_D1A8"),
    (0x9E80, "\
PRG0:9E80  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0x9E83, "\
PRG0:9E83  20 E2 D1      jsr PRG0_loc_D1E2 => TARGET PRG0_loc_D1E2"),
    (0x9E86, "\
PRG0:9E86  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0x9E89, "\
PRG0:9E89  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9E8B  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:9E8D  C9 33         cmp a, 0x33
PRG0:9E8F  90 03         bcc PRG0_loc_9E94 => TARGET PRG0_loc_9E94"),
    (0x9E91, "\
PRG0:9E91  38            set c
PRG0:9E92  E9 32         sbc a, 0x32"),
    (0x9E94, "\
                    PRG0_loc_9E94:
PRG0:9E94  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:9E96  0A            shl a
PRG0:9E97  A8            mov y, a
PRG0:9E98  B9 70 9D      ld  a, [PRG0_loc_9D70 + y]
PRG0:9E9B  AA            mov x, a
PRG0:9E9C  B9 71 9D      ld  a, [PRG0_loc_9D71 + y]
PRG0:9E9F  A8            mov y, a
PRG0:9EA0  20 51 FF      jsr PRG0_loc_FF51 => TARGET PRG0_loc_FF51"),
    (0x9EA3, "\
PRG0:9EA3  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0x9EA5, "\
                    PRG0_loc_9EA5:
PRG0:9EA5  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:9EA7  F0 FC         beq PRG0_loc_9EA5 => TARGET PRG0_loc_9EA5"),
    (0x9EA9, "\
PRG0:9EA9  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:9EAB  0A            shl a
PRG0:9EAC  A8            mov y, a
PRG0:9EAD  B9 D6 9D      ld  a, [PRG0_loc_9DD6 + y]
PRG0:9EB0  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:9EB2  B9 D7 9D      ld  a, [PRG0_loc_9DD7 + y]
PRG0:9EB5  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:9EB7  20 EA CD      jsr PRG0_loc_CDEA => TARGET PRG0_loc_CDEA"),
    (0x9EBA, "\
PRG0:9EBA  A4 0A         ld  y, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:9EBC  B9 3C 9E      ld  a, [PRG0_loc_9E3C + y]
PRG0:9EBF  48            psh a
PRG0:9EC0  0A            shl a
PRG0:9EC1  0A            shl a
PRG0:9EC2  0A            shl a
PRG0:9EC3  0A            shl a
PRG0:9EC4  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x9EC7, "\
PRG0:9EC7  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:9EC9  29 EF         and a, 0xEF
PRG0:9ECB  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:9ECD  68            pul a
PRG0:9ECE  29 10         and a, 0x10
PRG0:9ED0  05 11         or  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:9ED2  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:9ED4  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:9ED7  A9 00         li  a, 0
PRG0:9ED9  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:9EDB  A9 01         li  a, 1
PRG0:9EDD  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x9EE0, "\
PRG0:9EE0  20 05 A1      jsr PRG0_loc_A105 => TARGET PRG0_loc_A105"),
    (0x9EE3, "\
PRG0:9EE3  20 D1 A0      jsr PRG0_loc_A0D1 => TARGET PRG0_loc_A0D1"),
    (0x9EE6, "\
PRG0:9EE6  A9 FF         li  a, 0xFF
PRG0:9EE8  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x9EEB, "\
PRG0:9EEB  60            rts "),
    (0x9EEC, "\
                    PRG0_loc_9EEC:
PRG0:9EEC  A9 05         li  a, 5
PRG0:9EEE  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:9EF0  A9 00         li  a, 0
PRG0:9EF2  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:9EF4  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9EF6  D6 2A         dec [RAM_loc_002A + x]
PRG0:9EF8  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:9EFA  C9 32         cmp a, 0x32
PRG0:9EFC  90 03         bcc PRG0_loc_9F01 => TARGET PRG0_loc_9F01"),
    (0x9EFE, "\
PRG0:9EFE  38            set c
PRG0:9EFF  E9 32         sbc a, 0x32"),
    (0x9F01, "\
                    PRG0_loc_9F01:
PRG0:9F01  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:9F03  0A            shl a
PRG0:9F04  0A            shl a
PRG0:9F05  18            clr c
PRG0:9F06  65 07         adc a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:9F08  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:9F0A  F6 2A         inc [RAM_loc_002A + x]"),
    (0x9F0C, "\
                    PRG0_loc_9F0C:
PRG0:9F0C  20 EF A0      jsr PRG0_loc_A0EF => TARGET PRG0_loc_A0EF"),
    (0x9F0F, "\
PRG0:9F0F  A9 84         li  a, 0x84
PRG0:9F11  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:9F13  A9 88         li  a, 0x88
PRG0:9F15  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:9F17  20 EA CD      jsr PRG0_loc_CDEA => TARGET PRG0_loc_CDEA"),
    (0x9F1A, "\
PRG0:9F1A  20 4B D1      jsr PRG0_loc_D14B => TARGET PRG0_loc_D14B"),
    (0x9F1D, "\
PRG0:9F1D  20 40 FF      jsr PRG0_loc_FF40 => TARGET PRG0_loc_FF40"),
    (0x9F20, "\
PRG0:9F20  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:9F22  29 EF         and a, 0xEF
PRG0:9F24  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:9F26  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:9F29  20 55 D1      jsr PRG0_loc_D155 => TARGET PRG0_loc_D155"),
    (0x9F2C, "\
PRG0:9F2C  A9 01         li  a, 1
PRG0:9F2E  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0x9F31, "\
PRG0:9F31  A9 FF         li  a, 0xFF
PRG0:9F33  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0x9F36, "\
PRG0:9F36  20 23 A1      jsr PRG0_loc_A123 => TARGET PRG0_loc_A123"),
    (0x9F39, "\
PRG0:9F39  A9 00         li  a, 0
PRG0:9F3B  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]"),
    (0x9F3D, "\
                    PRG0_loc_9F3D:
PRG0:9F3D  A0 00         li  y, 0
PRG0:9F3F  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:9F41  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:9F43  48            psh a
PRG0:9F44  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:9F46  48            psh a
PRG0:9F47  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:9F49  48            psh a
PRG0:9F4A  20 4D A1      jsr PRG0_loc_A14D => TARGET PRG0_loc_A14D"),
    (0x9F4D, "\
PRG0:9F4D  AA            mov x, a
PRG0:9F4E  68            pul a
PRG0:9F4F  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:9F51  68            pul a
PRG0:9F52  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:9F54  68            pul a
PRG0:9F55  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:9F57  8A            mov a, x
PRG0:9F58  C9 04         cmp a, 4
PRG0:9F5A  F0 2E         beq PRG0_loc_9F8A => TARGET PRG0_loc_9F8A"),
    (0x9F5C, "\
PRG0:9F5C  C9 20         cmp a, 0x20
PRG0:9F5E  F0 2A         beq PRG0_loc_9F8A => TARGET PRG0_loc_9F8A"),
    (0x9F60, "\
PRG0:9F60  C9 08         cmp a, 8
PRG0:9F62  D0 4F         bne PRG0_loc_9FB3 => TARGET PRG0_loc_9FB3"),
    (0x9F64, "\
PRG0:9F64  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x9F67, "\
PRG0:9F67  AD 00 02      ld  a, [RAM_loc_0200 => READ RAM_loc_0200]
PRG0:9F6A  38            set c
PRG0:9F6B  E9 10         sbc a, 0x10
PRG0:9F6D  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:9F70  C6 09         dec [RAM_loc_0009 => READ+WRITE RAM_loc_0009]
PRG0:9F72  10 C9         bpl PRG0_loc_9F3D => TARGET PRG0_loc_9F3D"),
    (0x9F74, "\
PRG0:9F74  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:9F76  0A            shl a
PRG0:9F77  0A            shl a
PRG0:9F78  0A            shl a
PRG0:9F79  0A            shl a
PRG0:9F7A  18            clr c
PRG0:9F7B  6D 00 02      adc a, [RAM_loc_0200 => READ RAM_loc_0200]
PRG0:9F7E  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:9F81  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:9F83  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:9F85  C6 09         dec [RAM_loc_0009 => READ+WRITE RAM_loc_0009]
PRG0:9F87  4C 3D 9F      jmp PRG0_loc_9F3D => TARGET PRG0_loc_9F3D"),
    (0x9F8A, "\
                    PRG0_loc_9F8A:
PRG0:9F8A  20 45 A7      jsr PRG0_loc_A745 => TARGET PRG0_loc_A745"),
    (0x9F8D, "\
PRG0:9F8D  AD 00 02      ld  a, [RAM_loc_0200 => READ RAM_loc_0200]
PRG0:9F90  18            clr c
PRG0:9F91  69 10         adc a, 0x10
PRG0:9F93  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:9F96  E6 09         inc [RAM_loc_0009 => READ+WRITE RAM_loc_0009]
PRG0:9F98  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:9F9A  C5 08         cmp a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:9F9C  D0 15         bne PRG0_loc_9FB3 => TARGET PRG0_loc_9FB3"),
    (0x9F9E, "\
PRG0:9F9E  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:9FA0  0A            shl a
PRG0:9FA1  0A            shl a
PRG0:9FA2  0A            shl a
PRG0:9FA3  0A            shl a
PRG0:9FA4  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:9FA6  AD 00 02      ld  a, [RAM_loc_0200 => READ RAM_loc_0200]
PRG0:9FA9  38            set c
PRG0:9FAA  E5 09         sbc a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:9FAC  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:9FAF  A9 00         li  a, 0
PRG0:9FB1  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]"),
    (0x9FB3, "\
                    PRG0_loc_9FB3:
PRG0:9FB3  C9 80         cmp a, 0x80
PRG0:9FB5  F0 0B         beq PRG0_loc_9FC2 => TARGET PRG0_loc_9FC2"),
    (0x9FB7, "\
PRG0:9FB7  C9 40         cmp a, 0x40
PRG0:9FB9  F0 07         beq PRG0_loc_9FC2 => TARGET PRG0_loc_9FC2"),
    (0x9FBB, "\
PRG0:9FBB  C9 10         cmp a, 0x10
PRG0:9FBD  F0 03         beq PRG0_loc_9FC2 => TARGET PRG0_loc_9FC2"),
    (0x9FBF, "\
PRG0:9FBF  4C 3D 9F      jmp PRG0_loc_9F3D => TARGET PRG0_loc_9F3D"),
    (0x9FC2, "\
                    PRG0_loc_9FC2:
PRG0:9FC2  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:9FC4  45 07         xor a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:9FC6  48            psh a
PRG0:9FC7  20 EF A0      jsr PRG0_loc_A0EF => TARGET PRG0_loc_A0EF"),
    (0x9FCA, "\
PRG0:9FCA  20 E7 9A      jsr PRG0_loc_9AE7 => TARGET PRG0_loc_9AE7"),
    (0x9FCD, "\
PRG0:9FCD  68            pul a
PRG0:9FCE  D0 0C         bne PRG0_loc_9FDC => TARGET PRG0_loc_9FDC"),
    (0x9FD0, "\
PRG0:9FD0  E6 0C         inc [RAM_loc_000C => READ+WRITE RAM_loc_000C]
PRG0:9FD2  A2 82         li  x, 0x82
PRG0:9FD4  A0 4D         li  y, 0x4D
PRG0:9FD6  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9FD9, "\
PRG0:9FD9  4C EA 9F      jmp PRG0_loc_9FEA => TARGET PRG0_loc_9FEA"),
    (0x9FDC, "\
                    PRG0_loc_9FDC:
PRG0:9FDC  A2 82         li  x, 0x82
PRG0:9FDE  A0 58         li  y, 0x58
PRG0:9FE0  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9FE3, "\
PRG0:9FE3  A2 82         li  x, 0x82
PRG0:9FE5  A0 63         li  y, 0x63
PRG0:9FE7  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9FEA, "\
                    PRG0_loc_9FEA:
PRG0:9FEA  A2 83         li  x, 0x83
PRG0:9FEC  A0 08         li  y, 8
PRG0:9FEE  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0x9FF1, "\
PRG0:9FF1  A9 00         li  a, 0
PRG0:9FF3  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0x9FF6, "\
PRG0:9FF6  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:9FF8  29 EF         and a, 0xEF
PRG0:9FFA  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:9FFC  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:9FFF  A9 01         li  a, 1
PRG0:A001  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA004, "\
PRG0:A004  20 D1 A0      jsr PRG0_loc_A0D1 => TARGET PRG0_loc_A0D1"),
    (0xA007, "\
PRG0:A007  E6 0B         inc [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:A009  C6 0A         dec [RAM_loc_000A => READ+WRITE RAM_loc_000A]
PRG0:A00B  F0 03         beq PRG0_loc_A010 => TARGET PRG0_loc_A010"),
    (0xA00D, "\
PRG0:A00D  4C 0C 9F      jmp PRG0_loc_9F0C => TARGET PRG0_loc_9F0C"),
    (0xA010, "\
                    PRG0_loc_A010:
PRG0:A010  20 EF A0      jsr PRG0_loc_A0EF => TARGET PRG0_loc_A0EF"),
    (0xA013, "\
PRG0:A013  A2 82         li  x, 0x82
PRG0:A015  A0 7A         li  y, 0x7A
PRG0:A017  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA01A, "\
PRG0:A01A  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:A01C  C9 01         cmp a, 1
PRG0:A01E  F0 07         beq PRG0_loc_A027 => TARGET PRG0_loc_A027"),
    (0xA020, "\
PRG0:A020  A2 82         li  x, 0x82
PRG0:A022  A0 89         li  y, 0x89
PRG0:A024  4C 2B A0      jmp PRG0_loc_A02B => TARGET PRG0_loc_A02B"),
    (0xA027, "\
                    PRG0_loc_A027:
PRG0:A027  A2 82         li  x, 0x82
PRG0:A029  A0 A0         li  y, 0xA0"),
    (0xA02B, "\
                    PRG0_loc_A02B:
PRG0:A02B  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA02E, "\
PRG0:A02E  A2 21         li  x, 0x21
PRG0:A030  A0 35         li  y, 0x35
PRG0:A032  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:A034  20 67 D0      jsr PRG0_loc_D067 => TARGET PRG0_loc_D067"),
    (0xA037, "\
PRG0:A037  A9 01         li  a, 1
PRG0:A039  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA03C, "\
PRG0:A03C  20 05 A1      jsr PRG0_loc_A105 => TARGET PRG0_loc_A105"),
    (0xA03F, "\
PRG0:A03F  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0xA042, "\
PRG0:A042  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:A044  D0 0A         bne PRG0_loc_A050 => TARGET PRG0_loc_A050"),
    (0xA046, "\
PRG0:A046  A2 82         li  x, 0x82
PRG0:A048  A0 B6         li  y, 0xB6
PRG0:A04A  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA04D, "\
PRG0:A04D  4C C1 A0      jmp PRG0_loc_A0C1 => TARGET PRG0_loc_A0C1"),
    (0xA050, "\
                    PRG0_loc_A050:
PRG0:A050  A2 82         li  x, 0x82
PRG0:A052  A0 CF         li  y, 0xCF
PRG0:A054  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA057, "\
PRG0:A057  A2 82         li  x, 0x82
PRG0:A059  A0 DF         li  y, 0xDF
PRG0:A05B  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA05E, "\
PRG0:A05E  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A060  BD 71 07      ld  a, [RAM_loc_0771 + x]
PRG0:A063  18            clr c
PRG0:A064  65 0C         adc a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:A066  9D 71 07      st  a, [RAM_loc_0771 + x]
PRG0:A069  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:A06B  C9 0A         cmp a, 10
PRG0:A06D  90 18         bcc PRG0_loc_A087 => TARGET PRG0_loc_A087"),
    (0xA06F, "\
PRG0:A06F  38            set c
PRG0:A070  E9 0A         sbc a, 10
PRG0:A072  9D 71 07      st  a, [RAM_loc_0771 + x]
PRG0:A075  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:A077  F6 2C         inc [RAM_loc_002C + x]
PRG0:A079  A2 82         li  x, 0x82
PRG0:A07B  A0 E9         li  y, 0xE9
PRG0:A07D  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA080, "\
PRG0:A080  A2 82         li  x, 0x82
PRG0:A082  A0 EE         li  y, 0xEE
PRG0:A084  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA087, "\
                    PRG0_loc_A087:
PRG0:A087  A2 22         li  x, 0x22
PRG0:A089  A0 24         li  y, 0x24
PRG0:A08B  A9 FA         li  a, 0xFA
PRG0:A08D  20 67 D0      jsr PRG0_loc_D067 => TARGET PRG0_loc_D067"),
    (0xA090, "\
PRG0:A090  A6 0D         ld  x, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:A092  D0 08         bne PRG0_loc_A09C => TARGET PRG0_loc_A09C"),
    (0xA094, "\
PRG0:A094  A9 00         li  a, 0
PRG0:A096  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A099  4C C1 A0      jmp PRG0_loc_A0C1 => TARGET PRG0_loc_A0C1"),
    (0xA09C, "\
                    PRG0_loc_A09C:
PRG0:A09C  A9 D0         li  a, 0xD0
PRG0:A09E  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A0A1  A9 D2         li  a, 0xD2
PRG0:A0A3  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A0A6  CA            dec x
PRG0:A0A7  D0 F3         bne PRG0_loc_A09C => TARGET PRG0_loc_A09C"),
    (0xA0A9, "\
PRG0:A0A9  A2 22         li  x, 0x22
PRG0:A0AB  A0 44         li  y, 0x44
PRG0:A0AD  A9 FA         li  a, 0xFA
PRG0:A0AF  20 67 D0      jsr PRG0_loc_D067 => TARGET PRG0_loc_D067"),
    (0xA0B2, "\
PRG0:A0B2  A6 0D         ld  x, [RAM_loc_000D => READ RAM_loc_000D]"),
    (0xA0B4, "\
                    PRG0_loc_A0B4:
PRG0:A0B4  A9 D1         li  a, 0xD1
PRG0:A0B6  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A0B9  A9 D3         li  a, 0xD3
PRG0:A0BB  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A0BE  CA            dec x
PRG0:A0BF  D0 F3         bne PRG0_loc_A0B4 => TARGET PRG0_loc_A0B4"),
    (0xA0C1, "\
                    PRG0_loc_A0C1:
PRG0:A0C1  A2 83         li  x, 0x83
PRG0:A0C3  A0 08         li  y, 8
PRG0:A0C5  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA0C8, "\
PRG0:A0C8  A9 01         li  a, 1
PRG0:A0CA  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA0CD, "\
PRG0:A0CD  20 D1 A0      jsr PRG0_loc_A0D1 => TARGET PRG0_loc_A0D1"),
    (0xA0D0, "\
PRG0:A0D0  60            rts "),
    (0xA0D1, "\
                    PRG0_loc_A0D1:
PRG0:A0D1  20 23 A1      jsr PRG0_loc_A123 => TARGET PRG0_loc_A123"),
    (0xA0D4, "\
PRG0:A0D4  A2 00         li  x, 0"),
    (0xA0D6, "\
                    PRG0_loc_A0D6:
PRG0:A0D6  CA            dec x
PRG0:A0D7  D0 FD         bne PRG0_loc_A0D6 => TARGET PRG0_loc_A0D6"),
    (0xA0D9, "\
PRG0:A0D9  20 23 A1      jsr PRG0_loc_A123 => TARGET PRG0_loc_A123"),
    (0xA0DC, "\
PRG0:A0DC  20 39 A1      jsr PRG0_loc_A139 => TARGET PRG0_loc_A139"),
    (0xA0DF, "\
PRG0:A0DF  20 39 A1      jsr PRG0_loc_A139 => TARGET PRG0_loc_A139"),
    (0xA0E2, "\
PRG0:A0E2  20 39 A1      jsr PRG0_loc_A139 => TARGET PRG0_loc_A139"),
    (0xA0E5, "\
PRG0:A0E5  20 23 A1      jsr PRG0_loc_A123 => TARGET PRG0_loc_A123"),
    (0xA0E8, "\
PRG0:A0E8  A9 00         li  a, 0
PRG0:A0EA  85 18         st  a, [RAM_loc_0018 => WRITE RAM_loc_0018]
PRG0:A0EC  85 19         st  a, [RAM_loc_0019 => WRITE RAM_loc_0019]
PRG0:A0EE  60            rts "),
    (0xA0EF, "\
                    PRG0_loc_A0EF:
PRG0:A0EF  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0xA0F2, "\
PRG0:A0F2  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0xA0F5, "\
PRG0:A0F5  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0xA0F8, "\
PRG0:A0F8  20 A8 D1      jsr PRG0_loc_D1A8 => TARGET PRG0_loc_D1A8"),
    (0xA0FB, "\
PRG0:A0FB  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0xA0FE, "\
PRG0:A0FE  20 E2 D1      jsr PRG0_loc_D1E2 => TARGET PRG0_loc_D1E2"),
    (0xA101, "\
PRG0:A101  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0xA104, "\
PRG0:A104  60            rts "),
    (0xA105, "\
                    PRG0_loc_A105:
PRG0:A105  20 11 A1      jsr PRG0_loc_A111 => TARGET PRG0_loc_A111"),
    (0xA108, "\
PRG0:A108  20 11 A1      jsr PRG0_loc_A111 => TARGET PRG0_loc_A111"),
    (0xA10B, "\
PRG0:A10B  20 11 A1      jsr PRG0_loc_A111 => TARGET PRG0_loc_A111"),
    (0xA10E, "\
PRG0:A10E  20 11 A1      jsr PRG0_loc_A111 => TARGET PRG0_loc_A111"),
    (0xA111, "\
                    PRG0_loc_A111:
PRG0:A111  A9 02         li  a, 2
PRG0:A113  A2 00         li  x, 0
PRG0:A115  A0 00         li  y, 0"),
    (0xA117, "\
                    PRG0_loc_A117:
PRG0:A117  CA            dec x
PRG0:A118  D0 FD         bne PRG0_loc_A117 => TARGET PRG0_loc_A117"),
    (0xA11A, "\
PRG0:A11A  88            dec y
PRG0:A11B  D0 FA         bne PRG0_loc_A117 => TARGET PRG0_loc_A117"),
    (0xA11D, "\
PRG0:A11D  38            set c
PRG0:A11E  E9 01         sbc a, 1
PRG0:A120  D0 F5         bne PRG0_loc_A117 => TARGET PRG0_loc_A117"),
    (0xA122, "\
PRG0:A122  60            rts "),
    (0xA123, "\
                    PRG0_loc_A123:
PRG0:A123  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A125  C9 00         cmp a, 0
PRG0:A127  F0 08         beq PRG0_loc_A131 => TARGET PRG0_loc_A131"),
    (0xA129, "\
                    PRG0_loc_A129:
PRG0:A129  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA12C, "\
PRG0:A12C  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A12E  D0 F9         bne PRG0_loc_A129 => TARGET PRG0_loc_A129"),
    (0xA130, "\
PRG0:A130  60            rts "),
    (0xA131, "\
                    PRG0_loc_A131:
PRG0:A131  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA134, "\
PRG0:A134  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:A136  D0 F9         bne PRG0_loc_A131 => TARGET PRG0_loc_A131"),
    (0xA138, "\
PRG0:A138  60            rts "),
    (0xA139, "\
                    PRG0_loc_A139:
PRG0:A139  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A13B  F0 08         beq PRG0_loc_A145 => TARGET PRG0_loc_A145"),
    (0xA13D, "\
                    PRG0_loc_A13D:
PRG0:A13D  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA140, "\
PRG0:A140  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A142  F0 F9         beq PRG0_loc_A13D => TARGET PRG0_loc_A13D"),
    (0xA144, "\
PRG0:A144  60            rts "),
    (0xA145, "\
                    PRG0_loc_A145:
PRG0:A145  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA148, "\
PRG0:A148  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:A14A  F0 F9         beq PRG0_loc_A145 => TARGET PRG0_loc_A145"),
    (0xA14C, "\
PRG0:A14C  60            rts "),
    (0xA14D, "\
                    PRG0_loc_A14D:
PRG0:A14D  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:A14F  84 0B         st  y, [RAM_loc_000B => WRITE RAM_loc_000B]"),
    (0xA151, "\
                    PRG0_loc_A151:
PRG0:A151  20 B6 A1      jsr PRG0_loc_A1B6 => TARGET PRG0_loc_A1B6"),
    (0xA154, "\
PRG0:A154  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:A156  F0 07         beq PRG0_loc_A15F => TARGET PRG0_loc_A15F"),
    (0xA158, "\
PRG0:A158  C6 0B         dec [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:A15A  D0 03         bne PRG0_loc_A15F => TARGET PRG0_loc_A15F"),
    (0xA15C, "\
                    PRG0_loc_A15C:
PRG0:A15C  A9 00         li  a, 0
PRG0:A15E  60            rts "),
    (0xA15F, "\
                    PRG0_loc_A15F:
PRG0:A15F  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:A161  F0 14         beq PRG0_loc_A177 => TARGET PRG0_loc_A177"),
    (0xA163, "\
PRG0:A163  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA166, "\
PRG0:A166  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A168  D0 E7         bne PRG0_loc_A151 => TARGET PRG0_loc_A151"),
    (0xA16A, "\
PRG0:A16A  20 B6 A1      jsr PRG0_loc_A1B6 => TARGET PRG0_loc_A1B6"),
    (0xA16D, "\
PRG0:A16D  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA170, "\
PRG0:A170  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A172  D0 DD         bne PRG0_loc_A151 => TARGET PRG0_loc_A151"),
    (0xA174, "\
PRG0:A174  4C 88 A1      jmp PRG0_loc_A188 => TARGET PRG0_loc_A188"),
    (0xA177, "\
                    PRG0_loc_A177:
PRG0:A177  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA17A, "\
PRG0:A17A  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:A17C  D0 D3         bne PRG0_loc_A151 => TARGET PRG0_loc_A151"),
    (0xA17E, "\
PRG0:A17E  20 B6 A1      jsr PRG0_loc_A1B6 => TARGET PRG0_loc_A1B6"),
    (0xA181, "\
PRG0:A181  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA184, "\
PRG0:A184  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:A186  D0 C9         bne PRG0_loc_A151 => TARGET PRG0_loc_A151"),
    (0xA188, "\
                    PRG0_loc_A188:
PRG0:A188  20 B6 A1      jsr PRG0_loc_A1B6 => TARGET PRG0_loc_A1B6"),
    (0xA18B, "\
PRG0:A18B  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:A18D  F0 04         beq PRG0_loc_A193 => TARGET PRG0_loc_A193"),
    (0xA18F, "\
PRG0:A18F  C6 0B         dec [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:A191  F0 C9         beq PRG0_loc_A15C => TARGET PRG0_loc_A15C"),
    (0xA193, "\
                    PRG0_loc_A193:
PRG0:A193  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:A195  F0 08         beq PRG0_loc_A19F => TARGET PRG0_loc_A19F"),
    (0xA197, "\
PRG0:A197  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA19A, "\
PRG0:A19A  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A19C  4C A4 A1      jmp PRG0_loc_A1A4 => TARGET PRG0_loc_A1A4"),
    (0xA19F, "\
                    PRG0_loc_A19F:
PRG0:A19F  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA1A2, "\
PRG0:A1A2  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]"),
    (0xA1A4, "\
                    PRG0_loc_A1A4:
PRG0:A1A4  F0 E2         beq PRG0_loc_A188 => TARGET PRG0_loc_A188"),
    (0xA1A6, "\
PRG0:A1A6  A2 01         li  x, 1
PRG0:A1A8  86 0A         st  x, [RAM_loc_000A => WRITE RAM_loc_000A]"),
    (0xA1AA, "\
                    PRG0_loc_A1AA:
PRG0:A1AA  C5 0A         cmp a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:A1AC  F0 07         beq PRG0_loc_A1B5 => TARGET PRG0_loc_A1B5"),
    (0xA1AE, "\
PRG0:A1AE  06 0A         shl [RAM_loc_000A => READ+WRITE RAM_loc_000A]
PRG0:A1B0  90 F8         bcc PRG0_loc_A1AA => TARGET PRG0_loc_A1AA"),
    (0xA1B2, "\
PRG0:A1B2  4C 51 A1      jmp PRG0_loc_A151 => TARGET PRG0_loc_A151"),
    (0xA1B5, "\
                    PRG0_loc_A1B5:
PRG0:A1B5  60            rts "),
    (0xA1B6, "\
                    PRG0_loc_A1B6:
PRG0:A1B6  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xA1B8, "\
                    PRG0_loc_A1B8:
PRG0:A1B8  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:A1BA  F0 FC         beq PRG0_loc_A1B8 => TARGET PRG0_loc_A1B8"),
    (0xA1BC, "\
PRG0:A1BC  60            rts "),
    (0xA1BD, "\
                    PRG0_loc_A1BD:
PRG0:A1BD  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0xA1C0, "\
PRG0:A1C0  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0xA1C3, "\
PRG0:A1C3  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0xA1C6, "\
PRG0:A1C6  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0xA1C9, "\
PRG0:A1C9  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:A1CC  A9 20         li  a, 0x20
PRG0:A1CE  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:A1D1  A9 7F         li  a, 0x7F
PRG0:A1D3  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:A1D6  A9 FA         li  a, 0xFA
PRG0:A1D8  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A1DB  A9 00         li  a, 0
PRG0:A1DD  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:A1DF  A2 83         li  x, 0x83
PRG0:A1E1  A0 59         li  y, 0x59
PRG0:A1E3  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA1E6, "\
PRG0:A1E6  A2 83         li  x, 0x83
PRG0:A1E8  A0 65         li  y, 0x65
PRG0:A1EA  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA1ED, "\
PRG0:A1ED  A9 FA         li  a, 0xFA
PRG0:A1EF  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A1F2  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A1F5  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A1F7  E8            inc x
PRG0:A1F8  8E 07 20      st  x, [PPU_DATA => WRITE PPU_DATA]
PRG0:A1FB  A9 00         li  a, 0
PRG0:A1FD  85 48         st  a, [RAM_loc_0048 => WRITE RAM_loc_0048]
PRG0:A1FF  85 49         st  a, [RAM_loc_0049 => WRITE RAM_loc_0049]
PRG0:A201  85 4B         st  a, [RAM_loc_004B => WRITE RAM_loc_004B]
PRG0:A203  85 B8         st  a, [RAM_loc_00B8 => WRITE RAM_loc_00B8]
PRG0:A205  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xA208, "\
PRG0:A208  20 9A CF      jsr PRG0_loc_CF9A => TARGET PRG0_loc_CF9A"),
    (0xA20B, "\
PRG0:A20B  20 AD CF      jsr PRG0_loc_CFAD => TARGET PRG0_loc_CFAD"),
    (0xA20E, "\
PRG0:A20E  20 C0 CF      jsr PRG0_loc_CFC0 => TARGET PRG0_loc_CFC0"),
    (0xA211, "\
PRG0:A211  20 D1 CF      jsr PRG0_loc_CFD1 => TARGET PRG0_loc_CFD1"),
    (0xA214, "\
PRG0:A214  20 BE CE      jsr PRG0_loc_CEBE => TARGET PRG0_loc_CEBE"),
    (0xA217, "\
PRG0:A217  A9 02         li  a, 2
PRG0:A219  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA21C, "\
PRG0:A21C  A0 D7         li  y, 0xD7
PRG0:A21E  A2 79         li  x, 0x79
PRG0:A220  A9 00         li  a, 0
PRG0:A222  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA225, "\
PRG0:A225  A0 D7         li  y, 0xD7
PRG0:A227  A2 83         li  x, 0x83
PRG0:A229  A9 01         li  a, 1
PRG0:A22B  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA22E, "\
PRG0:A22E  A9 28         li  a, 0x28
PRG0:A230  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xA233, "\
PRG0:A233  A9 00         li  a, 0
PRG0:A235  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA238, "\
PRG0:A238  A9 01         li  a, 1
PRG0:A23A  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA23D, "\
PRG0:A23D  60            rts "),
    (0xA23E, "\
                    PRG0_loc_A23E:
PRG0:A23E  A2 83         li  x, 0x83
PRG0:A240  A0 29         li  y, 0x29
PRG0:A242  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA245, "\
PRG0:A245  A5 6F         ld  a, [RAM_loc_006F => READ RAM_loc_006F]
PRG0:A247  C9 FA         cmp a, 0xFA
PRG0:A249  D0 0E         bne PRG0_loc_A259 => TARGET PRG0_loc_A259"),
    (0xA24B, "\
PRG0:A24B  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A24E  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A251  A5 6E         ld  a, [RAM_loc_006E => READ RAM_loc_006E]
PRG0:A253  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A256  4C 7E A2      jmp PRG0_loc_A27E => TARGET PRG0_loc_A27E"),
    (0xA259, "\
                    PRG0_loc_A259:
PRG0:A259  A5 70         ld  a, [RAM_loc_0070 => READ RAM_loc_0070]
PRG0:A25B  C9 FA         cmp a, 0xFA
PRG0:A25D  D0 10         bne PRG0_loc_A26F => TARGET PRG0_loc_A26F"),
    (0xA25F, "\
PRG0:A25F  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A262  A5 6E         ld  a, [RAM_loc_006E => READ RAM_loc_006E]
PRG0:A264  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A267  A5 6F         ld  a, [RAM_loc_006F => READ RAM_loc_006F]
PRG0:A269  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A26C  4C 7E A2      jmp PRG0_loc_A27E => TARGET PRG0_loc_A27E"),
    (0xA26F, "\
                    PRG0_loc_A26F:
PRG0:A26F  A5 6E         ld  a, [RAM_loc_006E => READ RAM_loc_006E]
PRG0:A271  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A274  A5 6F         ld  a, [RAM_loc_006F => READ RAM_loc_006F]
PRG0:A276  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:A279  A5 70         ld  a, [RAM_loc_0070 => READ RAM_loc_0070]
PRG0:A27B  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]"),
    (0xA27E, "\
                    PRG0_loc_A27E:
PRG0:A27E  60            rts "),
    (0xA27F, "\
                    PRG0_loc_A27F:
PRG0:A27F  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xA281, "\
                    PRG0_loc_A281:
PRG0:A281  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:A283  F0 FC         beq PRG0_loc_A281 => TARGET PRG0_loc_A281"),
    (0xA285, "\
PRG0:A285  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0xA288, "\
PRG0:A288  20 E7 9A      jsr PRG0_loc_9AE7 => TARGET PRG0_loc_9AE7"),
    (0xA28B, "\
PRG0:A28B  A9 00         li  a, 0
PRG0:A28D  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xA290, "\
PRG0:A290  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:A292  29 EF         and a, 0xEF
PRG0:A294  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:A296  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:A299  20 00 D2      jsr PRG0_loc_D200 => TARGET PRG0_loc_D200"),
    (0xA29C, "\
PRG0:A29C  20 75 D1      jsr PRG0_loc_D175 => TARGET PRG0_loc_D175"),
    (0xA29F, "\
PRG0:A29F  20 A8 D1      jsr PRG0_loc_D1A8 => TARGET PRG0_loc_D1A8"),
    (0xA2A2, "\
PRG0:A2A2  20 AD D1      jsr PRG0_loc_D1AD => TARGET PRG0_loc_D1AD"),
    (0xA2A5, "\
PRG0:A2A5  20 E2 D1      jsr PRG0_loc_D1E2 => TARGET PRG0_loc_D1E2"),
    (0xA2A8, "\
PRG0:A2A8  20 99 CB      jsr PRG0_loc_CB99 => TARGET PRG0_loc_CB99"),
    (0xA2AB, "\
PRG0:A2AB  20 BA CB      jsr PRG0_loc_CBBA => TARGET PRG0_loc_CBBA"),
    (0xA2AE, "\
PRG0:A2AE  20 E7 D1      jsr PRG0_loc_D1E7 => TARGET PRG0_loc_D1E7"),
    (0xA2B1, "\
PRG0:A2B1  A5 15         ld  a, [RAM_loc_0015 => READ RAM_loc_0015]
PRG0:A2B3  C9 A7         cmp a, 0xA7
PRG0:A2B5  D0 03         bne PRG0_loc_A2BA => TARGET PRG0_loc_A2BA"),
    (0xA2B7, "\
PRG0:A2B7  4C 00 A4      jmp PRG0_loc_A400 => TARGET PRG0_loc_A400"),
    (0xA2BA, "\
                    PRG0_loc_A2BA:
PRG0:A2BA  A2 83         li  x, 0x83
PRG0:A2BC  A0 1E         li  y, 0x1E
PRG0:A2BE  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xA2C1, "\
PRG0:A2C1  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A2C3  E8            inc x
PRG0:A2C4  8E 07 20      st  x, [PPU_DATA => WRITE PPU_DATA]
PRG0:A2C7  20 3E A2      jsr PRG0_loc_A23E => TARGET PRG0_loc_A23E"),
    (0xA2CA, "\
PRG0:A2CA  A9 02         li  a, 2
PRG0:A2CC  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA2CF, "\
PRG0:A2CF  A0 D7         li  y, 0xD7
PRG0:A2D1  A2 5E         li  x, 0x5E
PRG0:A2D3  A9 00         li  a, 0
PRG0:A2D5  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA2D8, "\
PRG0:A2D8  A0 D7         li  y, 0xD7
PRG0:A2DA  A2 6D         li  x, 0x6D
PRG0:A2DC  A9 01         li  a, 1
PRG0:A2DE  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA2E1, "\
                    PRG0_loc_A2E1:
PRG0:A2E1  A9 23         li  a, 0x23
PRG0:A2E3  A4 DF         ld  y, [RAM_loc_00DF => READ RAM_loc_00DF]
PRG0:A2E5  C0 A5         cmp y, 0xA5
PRG0:A2E7  F0 0C         beq PRG0_loc_A2F5 => TARGET PRG0_loc_A2F5"),
    (0xA2E9, "\
PRG0:A2E9  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A2EB  B4 C6         ld  y, [RAM_loc_00C6 + x]
PRG0:A2ED  F0 06         beq PRG0_loc_A2F5 => TARGET PRG0_loc_A2F5"),
    (0xA2EF, "\
PRG0:A2EF  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xA2F2, "\
PRG0:A2F2  4C F8 A3      jmp PRG0_loc_A3F8 => TARGET PRG0_loc_A3F8"),
    (0xA2F5, "\
                    PRG0_loc_A2F5:
PRG0:A2F5  A8            mov y, a"),
    (0xA2F6, "\
                    PRG0_loc_A2F6:
PRG0:A2F6  A2 06         li  x, 6"),
    (0xA2F8, "\
                    PRG0_loc_A2F8:
PRG0:A2F8  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xA2FA, "\
                    PRG0_loc_A2FA:
PRG0:A2FA  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:A2FC  F0 FC         beq PRG0_loc_A2FA => TARGET PRG0_loc_A2FA"),
    (0xA2FE, "\
PRG0:A2FE  98            mov a, y
PRG0:A2FF  48            psh a
PRG0:A300  8A            mov a, x
PRG0:A301  48            psh a
PRG0:A302  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A304  F0 0E         beq PRG0_loc_A314 => TARGET PRG0_loc_A314"),
    (0xA306, "\
PRG0:A306  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA309, "\
PRG0:A309  A5 19         ld  a, [RAM_loc_0019 => READ RAM_loc_0019]
PRG0:A30B  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:A30D  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A30F  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:A311  4C 1F A3      jmp PRG0_loc_A31F => TARGET PRG0_loc_A31F"),
    (0xA314, "\
                    PRG0_loc_A314:
PRG0:A314  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA317, "\
PRG0:A317  A5 18         ld  a, [RAM_loc_0018 => READ RAM_loc_0018]
PRG0:A319  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:A31B  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:A31D  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]"),
    (0xA31F, "\
                    PRG0_loc_A31F:
PRG0:A31F  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A321  29 80         and a, 0x80
PRG0:A323  F0 50         beq PRG0_loc_A375 => TARGET PRG0_loc_A375"),
    (0xA325, "\
PRG0:A325  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A327  29 80         and a, 0x80
PRG0:A329  F0 4A         beq PRG0_loc_A375 => TARGET PRG0_loc_A375"),
    (0xA32B, "\
PRG0:A32B  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A32D  A5 DF         ld  a, [RAM_loc_00DF => READ RAM_loc_00DF]
PRG0:A32F  C9 A5         cmp a, 0xA5
PRG0:A331  F0 1B         beq PRG0_loc_A34E => TARGET PRG0_loc_A34E"),
    (0xA333, "\
PRG0:A333  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:A335  18            clr c
PRG0:A336  69 05         adc a, 5
PRG0:A338  C9 51         cmp a, 0x51
PRG0:A33A  90 20         bcc PRG0_loc_A35C => TARGET PRG0_loc_A35C"),
    (0xA33C, "\
PRG0:A33C  A9 51         li  a, 0x51
PRG0:A33E  4C 5C A3      jmp PRG0_loc_A35C => TARGET PRG0_loc_A35C"),
    (0xA341, "\
PRG0:A341 [13 unexplored byte(s)]
PRG0:A341 F6 2A B5 2A C9 65 90 15 A9 64 4C 5C A3"),
    (0xA34E, "\
                    PRG0_loc_A34E:
PRG0:A34E  F6 2A         inc [RAM_loc_002A + x]
PRG0:A350  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:A352  C9 65         cmp a, 0x65
PRG0:A354  90 08         bcc PRG0_loc_A35E => TARGET PRG0_loc_A35E"),
    (0xA356, "\
PRG0:A356  A9 A9         li  a, 0xA9
PRG0:A358  85 FF         st  a, [RAM_loc_00FF => WRITE RAM_loc_00FF]
PRG0:A35A  A9 01         li  a, 1"),
    (0xA35C, "\
                    PRG0_loc_A35C:
PRG0:A35C  95 2A         st  a, [RAM_loc_002A + x]"),
    (0xA35E, "\
                    PRG0_loc_A35E:
PRG0:A35E  A9 00         li  a, 0
PRG0:A360  95 C4         st  a, [RAM_loc_00C4 + x]
PRG0:A362  68            pul a
PRG0:A363  68            pul a
PRG0:A364  20 99 CB      jsr PRG0_loc_CB99 => TARGET PRG0_loc_CB99"),
    (0xA367, "\
PRG0:A367  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0xA36A, "\
PRG0:A36A  20 3E A2      jsr PRG0_loc_A23E => TARGET PRG0_loc_A23E"),
    (0xA36D, "\
PRG0:A36D  A9 02         li  a, 2
PRG0:A36F  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA372, "\
PRG0:A372  4C E1 A2      jmp PRG0_loc_A2E1 => TARGET PRG0_loc_A2E1"),
    (0xA375, "\
                    PRG0_loc_A375:
PRG0:A375  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A377  29 40         and a, 0x40
PRG0:A379  F0 33         beq PRG0_loc_A3AE => TARGET PRG0_loc_A3AE"),
    (0xA37B, "\
PRG0:A37B  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A37D  29 40         and a, 0x40
PRG0:A37F  F0 2D         beq PRG0_loc_A3AE => TARGET PRG0_loc_A3AE"),
    (0xA381, "\
PRG0:A381  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A383  A5 DF         ld  a, [RAM_loc_00DF => READ RAM_loc_00DF]
PRG0:A385  C9 A5         cmp a, 0xA5
PRG0:A387  F0 18         beq PRG0_loc_A3A1 => TARGET PRG0_loc_A3A1"),
    (0xA389, "\
PRG0:A389  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:A38B  38            set c
PRG0:A38C  E9 05         sbc a, 5
PRG0:A38E  90 03         bcc PRG0_loc_A393 => TARGET PRG0_loc_A393"),
    (0xA390, "\
PRG0:A390  4C 5C A3      jmp PRG0_loc_A35C => TARGET PRG0_loc_A35C"),
    (0xA393, "\
                    PRG0_loc_A393:
PRG0:A393  A9 01         li  a, 1
PRG0:A395  4C 5C A3      jmp PRG0_loc_A35C => TARGET PRG0_loc_A35C"),
    (0xA398, "\
PRG0:A398 [9 unexplored byte(s)]
PRG0:A398 D6 2A D0 C2 A9 01 4C 5C A3"),
    (0xA3A1, "\
                    PRG0_loc_A3A1:
PRG0:A3A1  D6 2A         dec [RAM_loc_002A + x]
PRG0:A3A3  D0 B9         bne PRG0_loc_A35E => TARGET PRG0_loc_A35E"),
    (0xA3A5, "\
PRG0:A3A5  A9 00         li  a, 0
PRG0:A3A7  85 FF         st  a, [RAM_loc_00FF => WRITE RAM_loc_00FF]
PRG0:A3A9  A9 64         li  a, 0x64
PRG0:A3AB  4C 5C A3      jmp PRG0_loc_A35C => TARGET PRG0_loc_A35C"),
    (0xA3AE, "\
                    PRG0_loc_A3AE:
PRG0:A3AE  A5 DF         ld  a, [RAM_loc_00DF => READ RAM_loc_00DF]
PRG0:A3B0  C9 A5         cmp a, 0xA5
PRG0:A3B2  F0 03         beq PRG0_loc_A3B7 => TARGET PRG0_loc_A3B7"),
    (0xA3B4, "\
PRG0:A3B4  4C E8 A3      jmp PRG0_loc_A3E8 => TARGET PRG0_loc_A3E8"),
    (0xA3B7, "\
                    PRG0_loc_A3B7:
PRG0:A3B7  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A3B9  29 10         and a, 0x10
PRG0:A3BB  F0 12         beq PRG0_loc_A3CF => TARGET PRG0_loc_A3CF"),
    (0xA3BD, "\
PRG0:A3BD  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A3BF  29 10         and a, 0x10
PRG0:A3C1  F0 0C         beq PRG0_loc_A3CF => TARGET PRG0_loc_A3CF"),
    (0xA3C3, "\
PRG0:A3C3  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A3C5  F6 2C         inc [RAM_loc_002C + x]
PRG0:A3C7  20 9A CF      jsr PRG0_loc_CF9A => TARGET PRG0_loc_CF9A"),
    (0xA3CA, "\
PRG0:A3CA  68            pul a
PRG0:A3CB  68            pul a
PRG0:A3CC  4C E1 A2      jmp PRG0_loc_A2E1 => TARGET PRG0_loc_A2E1"),
    (0xA3CF, "\
                    PRG0_loc_A3CF:
PRG0:A3CF  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A3D1  29 20         and a, 0x20
PRG0:A3D3  F0 13         beq PRG0_loc_A3E8 => TARGET PRG0_loc_A3E8"),
    (0xA3D5, "\
PRG0:A3D5  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A3D7  29 20         and a, 0x20
PRG0:A3D9  F0 0D         beq PRG0_loc_A3E8 => TARGET PRG0_loc_A3E8"),
    (0xA3DB, "\
PRG0:A3DB  A9 05         li  a, 5
PRG0:A3DD  85 46         st  a, [RAM_loc_0046 => WRITE RAM_loc_0046]
PRG0:A3DF  A9 20         li  a, 0x20
PRG0:A3E1  85 45         st  a, [RAM_loc_0045 => WRITE RAM_loc_0045]
PRG0:A3E3  68            pul a
PRG0:A3E4  68            pul a
PRG0:A3E5  4C E1 A2      jmp PRG0_loc_A2E1 => TARGET PRG0_loc_A2E1"),
    (0xA3E8, "\
                    PRG0_loc_A3E8:
PRG0:A3E8  68            pul a
PRG0:A3E9  AA            mov x, a
PRG0:A3EA  68            pul a
PRG0:A3EB  A8            mov y, a
PRG0:A3EC  CA            dec x
PRG0:A3ED  F0 03         beq PRG0_loc_A3F2 => TARGET PRG0_loc_A3F2"),
    (0xA3EF, "\
PRG0:A3EF  4C F8 A2      jmp PRG0_loc_A2F8 => TARGET PRG0_loc_A2F8"),
    (0xA3F2, "\
                    PRG0_loc_A3F2:
PRG0:A3F2  88            dec y
PRG0:A3F3  F0 03         beq PRG0_loc_A3F8 => TARGET PRG0_loc_A3F8"),
    (0xA3F5, "\
PRG0:A3F5  4C F6 A2      jmp PRG0_loc_A2F6 => TARGET PRG0_loc_A2F6"),
    (0xA3F8, "\
                    PRG0_loc_A3F8:
PRG0:A3F8  A9 FF         li  a, 0xFF
PRG0:A3FA  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA3FD, "\
PRG0:A3FD  20 34 D1      jsr PRG0_loc_D134 => TARGET PRG0_loc_D134"),
    (0xA400, "\
                    PRG0_loc_A400:
PRG0:A400  20 05 CC      jsr PRG0_loc_CC05 => TARGET PRG0_loc_CC05"),
    (0xA403, "\
PRG0:A403  20 13 CB      jsr PRG0_loc_CB13 => TARGET PRG0_loc_CB13"),
    (0xA406, "\
PRG0:A406  A9 0E         li  a, 14
PRG0:A408  20 44 D1      jsr PRG0_loc_D144 => TARGET PRG0_loc_D144"),
    (0xA40B, "\
PRG0:A40B  20 C7 A5      jsr PRG0_loc_A5C7 => TARGET PRG0_loc_A5C7"),
    (0xA40E, "\
PRG0:A40E  A9 00         li  a, 0
PRG0:A410  85 13         st  a, [RAM_loc_0013 => WRITE RAM_loc_0013]
PRG0:A412  85 D8         st  a, [RAM_loc_00D8 => WRITE RAM_loc_00D8]
PRG0:A414  85 D5         st  a, [RAM_loc_00D5 => WRITE RAM_loc_00D5]
PRG0:A416  A9 06         li  a, 6
PRG0:A418  85 4F         st  a, [RAM_loc_004F => WRITE RAM_loc_004F]"),
    (0xA41A, "\
                    PRG0_loc_A41A:
PRG0:A41A  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xA41C, "\
                    PRG0_loc_A41C:
PRG0:A41C  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:A41E  F0 FC         beq PRG0_loc_A41C => TARGET PRG0_loc_A41C"),
    (0xA420, "\
PRG0:A420  A5 43         ld  a, [RAM_loc_0043 => READ RAM_loc_0043]
PRG0:A422  F0 14         beq PRG0_loc_A438 => TARGET PRG0_loc_A438"),
    (0xA424, "\
PRG0:A424  A9 00         li  a, 0
PRG0:A426  85 43         st  a, [RAM_loc_0043 => WRITE RAM_loc_0043]
PRG0:A428  20 FB CF      jsr PRG0_loc_CFFB => TARGET PRG0_loc_CFFB"),
    (0xA42B, "\
PRG0:A42B  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:A42D  D0 09         bne PRG0_loc_A438 => TARGET PRG0_loc_A438"),
    (0xA42F, "\
PRG0:A42F  A5 92         ld  a, [RAM_loc_0092 => READ RAM_loc_0092]
PRG0:A431  D0 05         bne PRG0_loc_A438 => TARGET PRG0_loc_A438"),
    (0xA433, "\
PRG0:A433  A9 00         li  a, 0
PRG0:A435  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xA438, "\
                    PRG0_loc_A438:
PRG0:A438  20 1D A9      jsr PRG0_loc_A91D => TARGET PRG0_loc_A91D"),
    (0xA43B, "\
PRG0:A43B  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A43D  F0 0E         beq PRG0_loc_A44D => TARGET PRG0_loc_A44D"),
    (0xA43F, "\
PRG0:A43F  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA442, "\
PRG0:A442  A5 19         ld  a, [RAM_loc_0019 => READ RAM_loc_0019]
PRG0:A444  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:A446  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A448  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]
PRG0:A44A  4C 58 A4      jmp PRG0_loc_A458 => TARGET PRG0_loc_A458"),
    (0xA44D, "\
                    PRG0_loc_A44D:
PRG0:A44D  20 FA D0      jsr PRG0_loc_D0FA => TARGET PRG0_loc_D0FA"),
    (0xA450, "\
PRG0:A450  A5 18         ld  a, [RAM_loc_0018 => READ RAM_loc_0018]
PRG0:A452  85 1B         st  a, [RAM_loc_001B => WRITE RAM_loc_001B]
PRG0:A454  A5 16         ld  a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:A456  85 1A         st  a, [RAM_loc_001A => WRITE RAM_loc_001A]"),
    (0xA458, "\
                    PRG0_loc_A458:
PRG0:A458  A5 15         ld  a, [RAM_loc_0015 => READ RAM_loc_0015]
PRG0:A45A  C9 A7         cmp a, 0xA7
PRG0:A45C  D0 13         bne PRG0_loc_A471 => TARGET PRG0_loc_A471"),
    (0xA45E, "\
PRG0:A45E  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A460  D0 0C         bne PRG0_loc_A46E => TARGET PRG0_loc_A46E"),
    (0xA462, "\
PRG0:A462  20 17 D1      jsr PRG0_loc_D117 => TARGET PRG0_loc_D117"),
    (0xA465, "\
PRG0:A465  A5 17         ld  a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:A467  D0 05         bne PRG0_loc_A46E => TARGET PRG0_loc_A46E"),
    (0xA469, "\
PRG0:A469  20 2F 99      jsr PRG0_loc_992F => TARGET PRG0_loc_992F"),
    (0xA46C, "\
PRG0:A46C  90 03         bcc PRG0_loc_A471 => TARGET PRG0_loc_A471"),
    (0xA46E, "\
                    PRG0_loc_A46E:
PRG0:A46E  4C 0F A5      jmp PRG0_loc_A50F => TARGET PRG0_loc_A50F"),
    (0xA471, "\
                    PRG0_loc_A471:
PRG0:A471  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A473  29 30         and a, 0x30
PRG0:A475  C9 30         cmp a, 0x30
PRG0:A477  D0 13         bne PRG0_loc_A48C => TARGET PRG0_loc_A48C"),
    (0xA479, "\
PRG0:A479  A5 58         ld  a, [RAM_loc_0058 => READ RAM_loc_0058]
PRG0:A47B  F0 07         beq PRG0_loc_A484 => TARGET PRG0_loc_A484"),
    (0xA47D, "\
PRG0:A47D  A9 00         li  a, 0
PRG0:A47F  85 58         st  a, [RAM_loc_0058 => WRITE RAM_loc_0058]
PRG0:A481  20 C7 A5      jsr PRG0_loc_A5C7 => TARGET PRG0_loc_A5C7"),
    (0xA484, "\
                    PRG0_loc_A484:
PRG0:A484  A9 FF         li  a, 0xFF
PRG0:A486  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xA489, "\
PRG0:A489  4C CF A4      jmp PRG0_loc_A4CF => TARGET PRG0_loc_A4CF"),
    (0xA48C, "\
                    PRG0_loc_A48C:
PRG0:A48C  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A48E  29 10         and a, 0x10
PRG0:A490  F0 36         beq PRG0_loc_A4C8 => TARGET PRG0_loc_A4C8"),
    (0xA492, "\
PRG0:A492  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A494  29 10         and a, 0x10
PRG0:A496  F0 30         beq PRG0_loc_A4C8 => TARGET PRG0_loc_A4C8"),
    (0xA498, "\
PRG0:A498  A5 58         ld  a, [RAM_loc_0058 => READ RAM_loc_0058]
PRG0:A49A  49 FF         xor a, 0xFF
PRG0:A49C  85 58         st  a, [RAM_loc_0058 => WRITE RAM_loc_0058]
PRG0:A49E  F0 06         beq PRG0_loc_A4A6 => TARGET PRG0_loc_A4A6"),
    (0xA4A0, "\
PRG0:A4A0  20 E8 A5      jsr PRG0_loc_A5E8 => TARGET PRG0_loc_A5E8"),
    (0xA4A3, "\
PRG0:A4A3  4C C8 A4      jmp PRG0_loc_A4C8 => TARGET PRG0_loc_A4C8"),
    (0xA4A6, "\
                    PRG0_loc_A4A6:
PRG0:A4A6  A5 8C         ld  a, [RAM_loc_008C => READ RAM_loc_008C]
PRG0:A4A8  F0 06         beq PRG0_loc_A4B0 => TARGET PRG0_loc_A4B0"),
    (0xA4AA, "\
PRG0:A4AA  20 C7 A5      jsr PRG0_loc_A5C7 => TARGET PRG0_loc_A5C7"),
    (0xA4AD, "\
PRG0:A4AD  4C C8 A4      jmp PRG0_loc_A4C8 => TARGET PRG0_loc_A4C8"),
    (0xA4B0, "\
                    PRG0_loc_A4B0:
PRG0:A4B0  A5 4C         ld  a, [RAM_loc_004C => READ RAM_loc_004C]
PRG0:A4B2  F0 06         beq PRG0_loc_A4BA => TARGET PRG0_loc_A4BA"),
    (0xA4B4, "\
PRG0:A4B4  20 4B A6      jsr PRG0_loc_A64B => TARGET PRG0_loc_A64B"),
    (0xA4B7, "\
PRG0:A4B7  4C C8 A4      jmp PRG0_loc_A4C8 => TARGET PRG0_loc_A4C8"),
    (0xA4BA, "\
                    PRG0_loc_A4BA:
PRG0:A4BA  20 81 A7      jsr PRG0_loc_A781 => TARGET PRG0_loc_A781"),
    (0xA4BD, "\
PRG0:A4BD  B0 06         bcs PRG0_loc_A4C5 => TARGET PRG0_loc_A4C5"),
    (0xA4BF, "\
PRG0:A4BF  20 C7 A5      jsr PRG0_loc_A5C7 => TARGET PRG0_loc_A5C7"),
    (0xA4C2, "\
PRG0:A4C2  4C C8 A4      jmp PRG0_loc_A4C8 => TARGET PRG0_loc_A4C8"),
    (0xA4C5, "\
                    PRG0_loc_A4C5:
PRG0:A4C5  20 6C A6      jsr PRG0_loc_A66C => TARGET PRG0_loc_A66C"),
    (0xA4C8, "\
                    PRG0_loc_A4C8:
PRG0:A4C8  A5 58         ld  a, [RAM_loc_0058 => READ RAM_loc_0058]
PRG0:A4CA  F0 03         beq PRG0_loc_A4CF => TARGET PRG0_loc_A4CF"),
    (0xA4CC, "\
PRG0:A4CC  4C 1A A4      jmp PRG0_loc_A41A => TARGET PRG0_loc_A41A"),
    (0xA4CF, "\
                    PRG0_loc_A4CF:
PRG0:A4CF  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:A4D1  18            clr c
PRG0:A4D2  69 22         adc a, 0x22
PRG0:A4D4  85 4E         st  a, [RAM_loc_004E => WRITE RAM_loc_004E]
PRG0:A4D6  A9 F8         li  a, 0xF8
PRG0:A4D8  8D 04 02      st  a, [RAM_loc_0204 => WRITE RAM_loc_0204]
PRG0:A4DB  A9 01         li  a, 1
PRG0:A4DD  18            clr c
PRG0:A4DE  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:A4E0  0A            shl a
PRG0:A4E1  0A            shl a
PRG0:A4E2  D0 04         bne PRG0_loc_A4E8 => TARGET PRG0_loc_A4E8"),
    (0xA4E4, "\
PRG0:A4E4  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:A4E6  0A            shl a
PRG0:A4E7  0A            shl a"),
    (0xA4E8, "\
                    PRG0_loc_A4E8:
PRG0:A4E8  A8            mov y, a
PRG0:A4E9  A9 F8         li  a, 0xF8
PRG0:A4EB  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:A4EE  A9 3F         li  a, 0x3F
PRG0:A4F0  18            clr c
PRG0:A4F1  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:A4F3  0A            shl a
PRG0:A4F4  0A            shl a
PRG0:A4F5  D0 04         bne PRG0_loc_A4FB => TARGET PRG0_loc_A4FB"),
    (0xA4F7, "\
PRG0:A4F7  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:A4F9  0A            shl a
PRG0:A4FA  0A            shl a"),
    (0xA4FB, "\
                    PRG0_loc_A4FB:
PRG0:A4FB  A8            mov y, a
PRG0:A4FC  A9 F8         li  a, 0xF8
PRG0:A4FE  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:A501  20 9D A7      jsr PRG0_loc_A79D => TARGET PRG0_loc_A79D"),
    (0xA504, "\
PRG0:A504  A5 8C         ld  a, [RAM_loc_008C => READ RAM_loc_008C]
PRG0:A506  F0 16         beq PRG0_loc_A51E => TARGET PRG0_loc_A51E"),
    (0xA508, "\
PRG0:A508  20 64 A8      jsr PRG0_loc_A864 => TARGET PRG0_loc_A864"),
    (0xA50B, "\
PRG0:A50B  A5 8E         ld  a, [RAM_loc_008E => READ RAM_loc_008E]
PRG0:A50D  F0 58         beq PRG0_loc_A567 => TARGET PRG0_loc_A567"),
    (0xA50F, "\
                    PRG0_loc_A50F:
PRG0:A50F  A9 FF         li  a, 0xFF
PRG0:A511  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA514, "\
PRG0:A514  A9 00         li  a, 0
PRG0:A516  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A518  A9 00         li  a, 0
PRG0:A51A  85 99         st  a, [RAM_loc_0099 => WRITE RAM_loc_0099]
PRG0:A51C  38            set c
PRG0:A51D  60            rts "),
    (0xA51E, "\
                    PRG0_loc_A51E:
PRG0:A51E  A5 4C         ld  a, [RAM_loc_004C => READ RAM_loc_004C]
PRG0:A520  D0 45         bne PRG0_loc_A567 => TARGET PRG0_loc_A567"),
    (0xA522, "\
PRG0:A522  20 AE A8      jsr PRG0_loc_A8AE => TARGET PRG0_loc_A8AE"),
    (0xA525, "\
PRG0:A525  A5 5D         ld  a, [RAM_loc_005D => READ RAM_loc_005D]
PRG0:A527  F0 3B         beq PRG0_loc_A564 => TARGET PRG0_loc_A564"),
    (0xA529, "\
PRG0:A529  A9 FF         li  a, 0xFF
PRG0:A52B  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA52E, "\
PRG0:A52E  A9 00         li  a, 0
PRG0:A530  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A532  A9 06         li  a, 6
PRG0:A534  85 14         st  a, [RAM_loc_0014 => WRITE RAM_loc_0014]
PRG0:A536  20 2A A6      jsr PRG0_loc_A62A => TARGET PRG0_loc_A62A"),
    (0xA539, "\
PRG0:A539  A9 1E         li  a, 0x1E
PRG0:A53B  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xA53E, "\
PRG0:A53E  20 38 CE      jsr PRG0_loc_CE38 => TARGET PRG0_loc_CE38"),
    (0xA541, "\
PRG0:A541  A9 05         li  a, 5
PRG0:A543  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xA546, "\
PRG0:A546  20 71 CE      jsr PRG0_loc_CE71 => TARGET PRG0_loc_CE71"),
    (0xA549, "\
PRG0:A549  A9 0A         li  a, 10
PRG0:A54B  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xA54E, "\
PRG0:A54E  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A550  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:A552  C9 64         cmp a, 0x64
PRG0:A554  D0 08         bne PRG0_loc_A55E => TARGET PRG0_loc_A55E"),
    (0xA556, "\
PRG0:A556  20 94 CE      jsr PRG0_loc_CE94 => TARGET PRG0_loc_CE94"),
    (0xA559, "\
PRG0:A559  A9 14         li  a, 0x14
PRG0:A55B  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xA55E, "\
                    PRG0_loc_A55E:
PRG0:A55E  A9 00         li  a, 0
PRG0:A560  85 99         st  a, [RAM_loc_0099 => WRITE RAM_loc_0099]
PRG0:A562  18            clr c
PRG0:A563  60            rts "),
    (0xA564, "\
                    PRG0_loc_A564:
PRG0:A564  20 84 A8      jsr PRG0_loc_A884 => TARGET PRG0_loc_A884"),
    (0xA567, "\
                    PRG0_loc_A567:
PRG0:A567  20 13 CB      jsr PRG0_loc_CB13 => TARGET PRG0_loc_CB13"),
    (0xA56A, "\
PRG0:A56A  20 F8 A9      jsr PRG0_loc_A9F8 => TARGET PRG0_loc_A9F8"),
    (0xA56D, "\
PRG0:A56D  20 A1 AE      jsr PRG0_loc_AEA1 => TARGET PRG0_loc_AEA1"),
    (0xA570, "\
PRG0:A570  20 25 BA      jsr PRG0_loc_BA25 => TARGET PRG0_loc_BA25"),
    (0xA573, "\
PRG0:A573  20 75 B8      jsr PRG0_loc_B875 => TARGET PRG0_loc_B875"),
    (0xA576, "\
PRG0:A576  20 C4 B2      jsr PRG0_loc_B2C4 => TARGET PRG0_loc_B2C4"),
    (0xA579, "\
PRG0:A579  20 04 C1      jsr PRG0_loc_C104 => TARGET PRG0_loc_C104"),
    (0xA57C, "\
PRG0:A57C  20 F9 B5      jsr PRG0_loc_B5F9 => TARGET PRG0_loc_B5F9"),
    (0xA57F, "\
PRG0:A57F  20 03 B3      jsr PRG0_loc_B303 => TARGET PRG0_loc_B303"),
    (0xA582, "\
PRG0:A582  4C 1A A4      jmp PRG0_loc_A41A => TARGET PRG0_loc_A41A"),
    (0xA585, "\
                    PRG0_loc_A585:
PRG0:A585  A9 00         li  a, 0
PRG0:A587  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA58A, "\
PRG0:A58A  A9 01         li  a, 1
PRG0:A58C  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA58F, "\
PRG0:A58F  A9 00         li  a, 0
PRG0:A591  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A593  A0 D6         li  y, 0xD6
PRG0:A595  A2 EB         li  x, 0xEB
PRG0:A597  A9 00         li  a, 0
PRG0:A599  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA59C, "\
PRG0:A59C  A0 D7         li  y, 0xD7
PRG0:A59E  A2 33         li  x, 0x33
PRG0:A5A0  A9 01         li  a, 1
PRG0:A5A2  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA5A5, "\
PRG0:A5A5  60            rts "),
    (0xA5A6, "\
                    PRG0_loc_A5A6:
PRG0:A5A6  A9 00         li  a, 0
PRG0:A5A8  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA5AB, "\
PRG0:A5AB  A9 01         li  a, 1
PRG0:A5AD  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA5B0, "\
PRG0:A5B0  A9 00         li  a, 0
PRG0:A5B2  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A5B4  A0 D6         li  y, 0xD6
PRG0:A5B6  A2 C9         li  x, 0xC9
PRG0:A5B8  A9 00         li  a, 0
PRG0:A5BA  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA5BD, "\
PRG0:A5BD  A0 D6         li  y, 0xD6
PRG0:A5BF  A2 DE         li  x, 0xDE
PRG0:A5C1  A9 01         li  a, 1
PRG0:A5C3  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA5C6, "\
PRG0:A5C6  60            rts "),
    (0xA5C7, "\
                    PRG0_loc_A5C7:
PRG0:A5C7  A9 00         li  a, 0
PRG0:A5C9  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA5CC, "\
PRG0:A5CC  A9 01         li  a, 1
PRG0:A5CE  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA5D1, "\
PRG0:A5D1  A5 B9         ld  a, [RAM_loc_00B9 => READ RAM_loc_00B9]
PRG0:A5D3  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A5D5  A0 D2         li  y, 0xD2
PRG0:A5D7  A2 77         li  x, 0x77
PRG0:A5D9  A9 00         li  a, 0
PRG0:A5DB  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA5DE, "\
PRG0:A5DE  A0 D3         li  y, 0xD3
PRG0:A5E0  A2 F9         li  x, 0xF9
PRG0:A5E2  A9 01         li  a, 1
PRG0:A5E4  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA5E7, "\
PRG0:A5E7  60            rts "),
    (0xA5E8, "\
                    PRG0_loc_A5E8:
PRG0:A5E8  A9 00         li  a, 0
PRG0:A5EA  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA5ED, "\
PRG0:A5ED  A9 01         li  a, 1
PRG0:A5EF  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA5F2, "\
PRG0:A5F2  A9 00         li  a, 0
PRG0:A5F4  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A5F6  A0 D5         li  y, 0xD5
PRG0:A5F8  A2 90         li  x, 0x90
PRG0:A5FA  A9 00         li  a, 0
PRG0:A5FC  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA5FF, "\
PRG0:A5FF  A0 D5         li  y, 0xD5
PRG0:A601  A2 C3         li  x, 0xC3
PRG0:A603  A9 01         li  a, 1
PRG0:A605  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA608, "\
PRG0:A608  60            rts "),
    (0xA609, "\
                    PRG0_loc_A609:
PRG0:A609  A9 00         li  a, 0
PRG0:A60B  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA60E, "\
PRG0:A60E  A9 01         li  a, 1
PRG0:A610  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA613, "\
PRG0:A613  A9 00         li  a, 0
PRG0:A615  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A617  A0 D7         li  y, 0xD7
PRG0:A619  A2 90         li  x, 0x90
PRG0:A61B  A9 00         li  a, 0
PRG0:A61D  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA620, "\
PRG0:A620  A0 D7         li  y, 0xD7
PRG0:A622  A2 9B         li  x, 0x9B
PRG0:A624  A9 01         li  a, 1
PRG0:A626  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA629, "\
PRG0:A629  60            rts "),
    (0xA62A, "\
                    PRG0_loc_A62A:
PRG0:A62A  A9 00         li  a, 0
PRG0:A62C  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA62F, "\
PRG0:A62F  A9 01         li  a, 1
PRG0:A631  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA634, "\
PRG0:A634  A9 00         li  a, 0
PRG0:A636  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A638  A0 D7         li  y, 0xD7
PRG0:A63A  A2 A4         li  x, 0xA4
PRG0:A63C  A9 00         li  a, 0
PRG0:A63E  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA641, "\
PRG0:A641  A0 D7         li  y, 0xD7
PRG0:A643  A2 BA         li  x, 0xBA
PRG0:A645  A9 01         li  a, 1
PRG0:A647  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA64A, "\
PRG0:A64A  60            rts "),
    (0xA64B, "\
                    PRG0_loc_A64B:
PRG0:A64B  A9 00         li  a, 0
PRG0:A64D  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA650, "\
PRG0:A650  A9 01         li  a, 1
PRG0:A652  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA655, "\
PRG0:A655  A9 00         li  a, 0
PRG0:A657  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A659  A0 D6         li  y, 0xD6
PRG0:A65B  A2 A9         li  x, 0xA9
PRG0:A65D  A9 00         li  a, 0
PRG0:A65F  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA662, "\
PRG0:A662  A0 D6         li  y, 0xD6
PRG0:A664  A2 B9         li  x, 0xB9
PRG0:A666  A9 01         li  a, 1
PRG0:A668  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA66B, "\
PRG0:A66B  60            rts "),
    (0xA66C, "\
                    PRG0_loc_A66C:
PRG0:A66C  A9 00         li  a, 0
PRG0:A66E  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA671, "\
PRG0:A671  A9 01         li  a, 1
PRG0:A673  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xA676, "\
PRG0:A676  A9 00         li  a, 0
PRG0:A678  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:A67A  A0 D6         li  y, 0xD6
PRG0:A67C  A2 0E         li  x, 14
PRG0:A67E  A9 00         li  a, 0
PRG0:A680  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA683, "\
PRG0:A683  A0 D6         li  y, 0xD6
PRG0:A685  A2 60         li  x, 0x60
PRG0:A687  A9 01         li  a, 1
PRG0:A689  20 D0 D7      jsr PRG0_loc_D7D0 => TARGET PRG0_loc_D7D0"),
    (0xA68C, "\
PRG0:A68C  A9 FF         li  a, 0xFF
PRG0:A68E  85 BA         st  a, [RAM_loc_00BA => WRITE RAM_loc_00BA]
PRG0:A690  60            rts "),
    (0xA691, "\
                    PRG0_loc_A691:
PRG0:A691  48            psh a
PRG0:A692  8A            mov a, x
PRG0:A693  48            psh a
PRG0:A694  98            mov a, y
PRG0:A695  48            psh a
PRG0:A696  A0 D2         li  y, 0xD2
PRG0:A698  A2 47         li  x, 0x47
PRG0:A69A  A9 0C         li  a, 12
PRG0:A69C  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA69F, "\
PRG0:A69F  68            pul a
PRG0:A6A0  A8            mov y, a
PRG0:A6A1  68            pul a
PRG0:A6A2  AA            mov x, a
PRG0:A6A3  68            pul a
PRG0:A6A4  60            rts "),
    (0xA6A5, "\
PRG0:A6A5 [20 unexplored byte(s)]
PRG0:A6A5 48 8A 48 98 48 A0 D2 A2 4B A9 0C 20 0F D2 68 A8
PRG0:A6B5 68 AA 68 60"),
    (0xA6B9, "\
                    PRG0_loc_A6B9:
PRG0:A6B9  48            psh a
PRG0:A6BA  8A            mov a, x
PRG0:A6BB  48            psh a
PRG0:A6BC  98            mov a, y
PRG0:A6BD  48            psh a
PRG0:A6BE  A0 D2         li  y, 0xD2
PRG0:A6C0  A2 4F         li  x, 0x4F
PRG0:A6C2  A9 0C         li  a, 12
PRG0:A6C4  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA6C7, "\
PRG0:A6C7  68            pul a
PRG0:A6C8  A8            mov y, a
PRG0:A6C9  68            pul a
PRG0:A6CA  AA            mov x, a
PRG0:A6CB  68            pul a
PRG0:A6CC  60            rts "),
    (0xA6CD, "\
                    PRG0_loc_A6CD:
PRG0:A6CD  48            psh a
PRG0:A6CE  8A            mov a, x
PRG0:A6CF  48            psh a
PRG0:A6D0  98            mov a, y
PRG0:A6D1  48            psh a
PRG0:A6D2  A0 D2         li  y, 0xD2
PRG0:A6D4  A2 53         li  x, 0x53
PRG0:A6D6  A9 0C         li  a, 12
PRG0:A6D8  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA6DB, "\
PRG0:A6DB  68            pul a
PRG0:A6DC  A8            mov y, a
PRG0:A6DD  68            pul a
PRG0:A6DE  AA            mov x, a
PRG0:A6DF  68            pul a
PRG0:A6E0  60            rts "),
    (0xA6E1, "\
                    PRG0_loc_A6E1:
PRG0:A6E1  48            psh a
PRG0:A6E2  8A            mov a, x
PRG0:A6E3  48            psh a
PRG0:A6E4  98            mov a, y
PRG0:A6E5  48            psh a
PRG0:A6E6  A0 D2         li  y, 0xD2
PRG0:A6E8  A2 57         li  x, 0x57
PRG0:A6EA  A9 08         li  a, 8
PRG0:A6EC  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA6EF, "\
PRG0:A6EF  68            pul a
PRG0:A6F0  A8            mov y, a
PRG0:A6F1  68            pul a
PRG0:A6F2  AA            mov x, a
PRG0:A6F3  68            pul a
PRG0:A6F4  60            rts "),
    (0xA6F5, "\
PRG0:A6F5 [40 unexplored byte(s)]
PRG0:A6F5 48 8A 48 98 48 A0 D2 A2 5B A9 08 20 0F D2 68 A8
PRG0:A705 68 AA 68 60 48 8A 48 98 48 A0 D2 A2 5F A9 08 20
PRG0:A715 0F D2 68 A8 68 AA 68 60"),
    (0xA71D, "\
                    PRG0_loc_A71D:
PRG0:A71D  48            psh a
PRG0:A71E  8A            mov a, x
PRG0:A71F  48            psh a
PRG0:A720  98            mov a, y
PRG0:A721  48            psh a
PRG0:A722  A0 D2         li  y, 0xD2
PRG0:A724  A2 63         li  x, 0x63
PRG0:A726  A9 0C         li  a, 12
PRG0:A728  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA72B, "\
PRG0:A72B  68            pul a
PRG0:A72C  A8            mov y, a
PRG0:A72D  68            pul a
PRG0:A72E  AA            mov x, a
PRG0:A72F  68            pul a
PRG0:A730  60            rts "),
    (0xA731, "\
                    PRG0_loc_A731:
PRG0:A731  48            psh a
PRG0:A732  8A            mov a, x
PRG0:A733  48            psh a
PRG0:A734  98            mov a, y
PRG0:A735  48            psh a
PRG0:A736  A0 D2         li  y, 0xD2
PRG0:A738  A2 67         li  x, 0x67
PRG0:A73A  A9 08         li  a, 8
PRG0:A73C  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA73F, "\
PRG0:A73F  68            pul a
PRG0:A740  A8            mov y, a
PRG0:A741  68            pul a
PRG0:A742  AA            mov x, a
PRG0:A743  68            pul a
PRG0:A744  60            rts "),
    (0xA745, "\
                    PRG0_loc_A745:
PRG0:A745  48            psh a
PRG0:A746  8A            mov a, x
PRG0:A747  48            psh a
PRG0:A748  98            mov a, y
PRG0:A749  48            psh a
PRG0:A74A  A0 D2         li  y, 0xD2
PRG0:A74C  A2 6B         li  x, 0x6B
PRG0:A74E  A9 08         li  a, 8
PRG0:A750  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA753, "\
PRG0:A753  68            pul a
PRG0:A754  A8            mov y, a
PRG0:A755  68            pul a
PRG0:A756  AA            mov x, a
PRG0:A757  68            pul a
PRG0:A758  60            rts "),
    (0xA759, "\
                    PRG0_loc_A759:
PRG0:A759  48            psh a
PRG0:A75A  8A            mov a, x
PRG0:A75B  48            psh a
PRG0:A75C  98            mov a, y
PRG0:A75D  48            psh a
PRG0:A75E  A0 D2         li  y, 0xD2
PRG0:A760  A2 6F         li  x, 0x6F
PRG0:A762  A9 00         li  a, 0
PRG0:A764  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA767, "\
PRG0:A767  68            pul a
PRG0:A768  A8            mov y, a
PRG0:A769  68            pul a
PRG0:A76A  AA            mov x, a
PRG0:A76B  68            pul a
PRG0:A76C  60            rts "),
    (0xA76D, "\
                    PRG0_loc_A76D:
PRG0:A76D  48            psh a
PRG0:A76E  8A            mov a, x
PRG0:A76F  48            psh a
PRG0:A770  98            mov a, y
PRG0:A771  48            psh a
PRG0:A772  A0 D2         li  y, 0xD2
PRG0:A774  A2 73         li  x, 0x73
PRG0:A776  A9 00         li  a, 0
PRG0:A778  20 0F D2      jsr PRG0_loc_D20F => TARGET PRG0_loc_D20F"),
    (0xA77B, "\
PRG0:A77B  68            pul a
PRG0:A77C  A8            mov y, a
PRG0:A77D  68            pul a
PRG0:A77E  AA            mov x, a
PRG0:A77F  68            pul a
PRG0:A780  60            rts "),
    (0xA781, "\
                    PRG0_loc_A781:
PRG0:A781  A5 48         ld  a, [RAM_loc_0048 => READ RAM_loc_0048]
PRG0:A783  C9 16         cmp a, 0x16
PRG0:A785  B0 14         bcs PRG0_loc_A79B => TARGET PRG0_loc_A79B"),
    (0xA787, "\
PRG0:A787  A5 49         ld  a, [RAM_loc_0049 => READ RAM_loc_0049]
PRG0:A789  C9 16         cmp a, 0x16
PRG0:A78B  B0 0E         bcs PRG0_loc_A79B => TARGET PRG0_loc_A79B"),
    (0xA78D, "\
PRG0:A78D  A5 4B         ld  a, [RAM_loc_004B => READ RAM_loc_004B]
PRG0:A78F  C9 16         cmp a, 0x16
PRG0:A791  B0 08         bcs PRG0_loc_A79B => TARGET PRG0_loc_A79B"),
    (0xA793, "\
PRG0:A793  A5 B8         ld  a, [RAM_loc_00B8 => READ RAM_loc_00B8]
PRG0:A795  C9 16         cmp a, 0x16
PRG0:A797  B0 02         bcs PRG0_loc_A79B => TARGET PRG0_loc_A79B"),
    (0xA799, "\
PRG0:A799  18            clr c
PRG0:A79A  60            rts "),
    (0xA79B, "\
                    PRG0_loc_A79B:
PRG0:A79B  38            set c
PRG0:A79C  60            rts "),
    (0xA79D, "\
                    PRG0_loc_A79D:
PRG0:A79D  C6 4F         dec [RAM_loc_004F => READ+WRITE RAM_loc_004F]
PRG0:A79F  D0 74         bne PRG0_loc_A815 => TARGET PRG0_loc_A815"),
    (0xA7A1, "\
PRG0:A7A1  A9 06         li  a, 6
PRG0:A7A3  85 4F         st  a, [RAM_loc_004F => WRITE RAM_loc_004F]
PRG0:A7A5  A5 48         ld  a, [RAM_loc_0048 => READ RAM_loc_0048]
PRG0:A7A7  F0 02         beq PRG0_loc_A7AB => TARGET PRG0_loc_A7AB"),
    (0xA7A9, "\
PRG0:A7A9  C6 48         dec [RAM_loc_0048 => READ+WRITE RAM_loc_0048]"),
    (0xA7AB, "\
                    PRG0_loc_A7AB:
PRG0:A7AB  A5 49         ld  a, [RAM_loc_0049 => READ RAM_loc_0049]
PRG0:A7AD  F0 02         beq PRG0_loc_A7B1 => TARGET PRG0_loc_A7B1"),
    (0xA7AF, "\
PRG0:A7AF  C6 49         dec [RAM_loc_0049 => READ+WRITE RAM_loc_0049]"),
    (0xA7B1, "\
                    PRG0_loc_A7B1:
PRG0:A7B1  A5 4A         ld  a, [RAM_loc_004A => READ RAM_loc_004A]
PRG0:A7B3  F0 02         beq PRG0_loc_A7B7 => TARGET PRG0_loc_A7B7"),
    (0xA7B5, "\
PRG0:A7B5  C6 4A         dec [RAM_loc_004A => READ+WRITE RAM_loc_004A]"),
    (0xA7B7, "\
                    PRG0_loc_A7B7:
PRG0:A7B7  A5 4B         ld  a, [RAM_loc_004B => READ RAM_loc_004B]
PRG0:A7B9  F0 02         beq PRG0_loc_A7BD => TARGET PRG0_loc_A7BD"),
    (0xA7BB, "\
PRG0:A7BB  C6 4B         dec [RAM_loc_004B => READ+WRITE RAM_loc_004B]"),
    (0xA7BD, "\
                    PRG0_loc_A7BD:
PRG0:A7BD  A5 B8         ld  a, [RAM_loc_00B8 => READ RAM_loc_00B8]
PRG0:A7BF  F0 02         beq PRG0_loc_A7C3 => TARGET PRG0_loc_A7C3"),
    (0xA7C1, "\
PRG0:A7C1  C6 B8         dec [RAM_loc_00B8 => READ+WRITE RAM_loc_00B8]"),
    (0xA7C3, "\
                    PRG0_loc_A7C3:
PRG0:A7C3  A5 4C         ld  a, [RAM_loc_004C => READ RAM_loc_004C]
PRG0:A7C5  F0 23         beq PRG0_loc_A7EA => TARGET PRG0_loc_A7EA"),
    (0xA7C7, "\
PRG0:A7C7  C6 4C         dec [RAM_loc_004C => READ+WRITE RAM_loc_004C]
PRG0:A7C9  D0 1F         bne PRG0_loc_A7EA => TARGET PRG0_loc_A7EA"),
    (0xA7CB, "\
PRG0:A7CB  A6 97         ld  x, [RAM_loc_0097 => READ RAM_loc_0097]
PRG0:A7CD  A4 98         ld  y, [RAM_loc_0098 => READ RAM_loc_0098]
PRG0:A7CF  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xA7D2, "\
PRG0:A7D2  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xA7D5, "\
PRG0:A7D5  A5 8C         ld  a, [RAM_loc_008C => READ RAM_loc_008C]
PRG0:A7D7  D0 29         bne PRG0_loc_A802 => TARGET PRG0_loc_A802"),
    (0xA7D9, "\
PRG0:A7D9  20 81 A7      jsr PRG0_loc_A781 => TARGET PRG0_loc_A781"),
    (0xA7DC, "\
PRG0:A7DC  B0 06         bcs PRG0_loc_A7E4 => TARGET PRG0_loc_A7E4"),
    (0xA7DE, "\
PRG0:A7DE  20 C7 A5      jsr PRG0_loc_A5C7 => TARGET PRG0_loc_A5C7"),
    (0xA7E1, "\
PRG0:A7E1  4C EF A7      jmp PRG0_loc_A7EF => TARGET PRG0_loc_A7EF"),
    (0xA7E4, "\
                    PRG0_loc_A7E4:
PRG0:A7E4  20 6C A6      jsr PRG0_loc_A66C => TARGET PRG0_loc_A66C"),
    (0xA7E7, "\
PRG0:A7E7  4C 02 A8      jmp PRG0_loc_A802 => TARGET PRG0_loc_A802"),
    (0xA7EA, "\
                    PRG0_loc_A7EA:
PRG0:A7EA  20 81 A7      jsr PRG0_loc_A781 => TARGET PRG0_loc_A781"),
    (0xA7ED, "\
PRG0:A7ED  B0 13         bcs PRG0_loc_A802 => TARGET PRG0_loc_A802"),
    (0xA7EF, "\
                    PRG0_loc_A7EF:
PRG0:A7EF  A5 BA         ld  a, [RAM_loc_00BA => READ RAM_loc_00BA]
PRG0:A7F1  F0 0F         beq PRG0_loc_A802 => TARGET PRG0_loc_A802"),
    (0xA7F3, "\
PRG0:A7F3  A9 00         li  a, 0
PRG0:A7F5  85 BA         st  a, [RAM_loc_00BA => WRITE RAM_loc_00BA]
PRG0:A7F7  A5 4C         ld  a, [RAM_loc_004C => READ RAM_loc_004C]
PRG0:A7F9  D0 07         bne PRG0_loc_A802 => TARGET PRG0_loc_A802"),
    (0xA7FB, "\
PRG0:A7FB  A5 8C         ld  a, [RAM_loc_008C => READ RAM_loc_008C]
PRG0:A7FD  D0 03         bne PRG0_loc_A802 => TARGET PRG0_loc_A802"),
    (0xA7FF, "\
PRG0:A7FF  20 C7 A5      jsr PRG0_loc_A5C7 => TARGET PRG0_loc_A5C7"),
    (0xA802, "\
                    PRG0_loc_A802:
PRG0:A802  A5 8F         ld  a, [RAM_loc_008F => READ RAM_loc_008F]
PRG0:A804  F0 0F         beq PRG0_loc_A815 => TARGET PRG0_loc_A815"),
    (0xA806, "\
PRG0:A806  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:A808  49 03         xor a, 3
PRG0:A80A  85 55         st  a, [RAM_loc_0055 => WRITE RAM_loc_0055]
PRG0:A80C  C6 8F         dec [RAM_loc_008F => READ+WRITE RAM_loc_008F]
PRG0:A80E  D0 05         bne PRG0_loc_A815 => TARGET PRG0_loc_A815"),
    (0xA810, "\
PRG0:A810  A9 FF         li  a, 0xFF
PRG0:A812  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xA815, "\
                    PRG0_loc_A815:
PRG0:A815  60            rts "),
    (0xA816, "\
                    PRG0_loc_A816:
PRG0:A816  48            psh a
PRG0:A817  A5 8C         ld  a, [RAM_loc_008C => READ RAM_loc_008C]
PRG0:A819  D0 47         bne PRG0_loc_A862 => TARGET PRG0_loc_A862"),
    (0xA81B, "\
PRG0:A81B  A0 1B         li  y, 0x1B
PRG0:A81D  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:A820  85 8D         st  a, [RAM_loc_008D => WRITE RAM_loc_008D]
PRG0:A822  84 8C         st  y, [RAM_loc_008C => WRITE RAM_loc_008C]
PRG0:A824  A9 46         li  a, 0x46
PRG0:A826  85 56         st  a, [RAM_loc_0056 => WRITE RAM_loc_0056]
PRG0:A828  A9 00         li  a, 0
PRG0:A82A  85 57         st  a, [RAM_loc_0057 => WRITE RAM_loc_0057]
PRG0:A82C  85 8F         st  a, [RAM_loc_008F => WRITE RAM_loc_008F]
PRG0:A82E  A9 00         li  a, 0
PRG0:A830  85 55         st  a, [RAM_loc_0055 => WRITE RAM_loc_0055]
PRG0:A832  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:A834  D6 2C         dec [RAM_loc_002C + x]
PRG0:A836  20 9A CF      jsr PRG0_loc_CF9A => TARGET PRG0_loc_CF9A"),
    (0xA839, "\
PRG0:A839  68            pul a
PRG0:A83A  C9 00         cmp a, 0
PRG0:A83C  F0 20         beq PRG0_loc_A85E => TARGET PRG0_loc_A85E"),
    (0xA83E, "\
PRG0:A83E  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:A840  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:A842  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:A844  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xA847, "\
PRG0:A847  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:A849  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:A84B  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:A84D  C9 09         cmp a, 9
PRG0:A84F  90 01         bcc PRG0_loc_A852 => TARGET PRG0_loc_A852"),
    (0xA851, "\
PRG0:A851  E8            inc x"),
    (0xA852, "\
                    PRG0_loc_A852:
PRG0:A852  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:A854  C9 09         cmp a, 9
PRG0:A856  90 01         bcc PRG0_loc_A859 => TARGET PRG0_loc_A859"),
    (0xA858, "\
PRG0:A858  C8            inc y"),
    (0xA859, "\
                    PRG0_loc_A859:
PRG0:A859  A9 06         li  a, 6
PRG0:A85B  20 05 AF      jsr PRG0_loc_AF05 => TARGET PRG0_loc_AF05"),
    (0xA85E, "\
                    PRG0_loc_A85E:
PRG0:A85E  20 09 A6      jsr PRG0_loc_A609 => TARGET PRG0_loc_A609"),
    (0xA861, "\
PRG0:A861  60            rts "),
    (0xA862, "\
                    PRG0_loc_A862:
PRG0:A862  68            pul a
PRG0:A863  60            rts "),
    (0xA864, "\
                    PRG0_loc_A864:
PRG0:A864  C6 8D         dec [RAM_loc_008D => READ+WRITE RAM_loc_008D]
PRG0:A866  D0 1B         bne PRG0_loc_A883 => TARGET PRG0_loc_A883"),
    (0xA868, "\
PRG0:A868  18            clr c
PRG0:A869  69 02         adc a, 2
PRG0:A86B  85 8C         st  a, [RAM_loc_008C => WRITE RAM_loc_008C]
PRG0:A86D  A8            mov y, a
PRG0:A86E  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:A871  D0 09         bne PRG0_loc_A87C => TARGET PRG0_loc_A87C"),
    (0xA873, "\
PRG0:A873  85 8C         st  a, [RAM_loc_008C => WRITE RAM_loc_008C]
PRG0:A875  A9 01         li  a, 1
PRG0:A877  85 8E         st  a, [RAM_loc_008E => WRITE RAM_loc_008E]
PRG0:A879  4C 7E A8      jmp PRG0_loc_A87E => TARGET PRG0_loc_A87E"),
    (0xA87C, "\
                    PRG0_loc_A87C:
PRG0:A87C  85 8D         st  a, [RAM_loc_008D => WRITE RAM_loc_008D]"),
    (0xA87E, "\
                    PRG0_loc_A87E:
PRG0:A87E  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:A881  85 56         st  a, [RAM_loc_0056 => WRITE RAM_loc_0056]"),
    (0xA883, "\
                    PRG0_loc_A883:
PRG0:A883  60            rts "),
    (0xA884, "\
                    PRG0_loc_A884:
PRG0:A884  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A886  29 80         and a, 0x80
PRG0:A888  F0 10         beq PRG0_loc_A89A => TARGET PRG0_loc_A89A"),
    (0xA88A, "\
PRG0:A88A  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A88C  29 80         and a, 0x80
PRG0:A88E  F0 0A         beq PRG0_loc_A89A => TARGET PRG0_loc_A89A"),
    (0xA890, "\
PRG0:A890  A5 47         ld  a, [RAM_loc_0047 => READ RAM_loc_0047]
PRG0:A892  C5 46         cmp a, [RAM_loc_0046 => READ RAM_loc_0046]
PRG0:A894  B0 04         bcs PRG0_loc_A89A => TARGET PRG0_loc_A89A"),
    (0xA896, "\
PRG0:A896  20 46 A9      jsr PRG0_loc_A946 => TARGET PRG0_loc_A946"),
    (0xA899, "\
PRG0:A899  60            rts "),
    (0xA89A, "\
                    PRG0_loc_A89A:
PRG0:A89A  A5 1B         ld  a, [RAM_loc_001B => READ RAM_loc_001B]
PRG0:A89C  29 40         and a, 0x40
PRG0:A89E  F0 0D         beq PRG0_loc_A8AD => TARGET PRG0_loc_A8AD"),
    (0xA8A0, "\
PRG0:A8A0  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A8A2  29 40         and a, 0x40
PRG0:A8A4  F0 07         beq PRG0_loc_A8AD => TARGET PRG0_loc_A8AD"),
    (0xA8A6, "\
PRG0:A8A6  A5 3E         ld  a, [RAM_loc_003E => READ RAM_loc_003E]
PRG0:A8A8  F0 03         beq PRG0_loc_A8AD => TARGET PRG0_loc_A8AD"),
    (0xA8AA, "\
PRG0:A8AA  20 B6 AD      jsr PRG0_loc_ADB6 => TARGET PRG0_loc_ADB6"),
    (0xA8AD, "\
                    PRG0_loc_A8AD:
PRG0:A8AD  60            rts "),
    (0xA8AE, "\
                    PRG0_loc_A8AE:
PRG0:A8AE  A9 00         li  a, 0
PRG0:A8B0  85 4D         st  a, [RAM_loc_004D => WRITE RAM_loc_004D]
PRG0:A8B2  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A8B4  29 0F         and a, 15
PRG0:A8B6  D0 04         bne PRG0_loc_A8BC => TARGET PRG0_loc_A8BC"),
    (0xA8B8, "\
PRG0:A8B8  A9 00         li  a, 0
PRG0:A8BA  85 C0         st  a, [RAM_loc_00C0 => WRITE RAM_loc_00C0]"),
    (0xA8BC, "\
                    PRG0_loc_A8BC:
PRG0:A8BC  C9 02         cmp a, 2
PRG0:A8BE  F0 07         beq PRG0_loc_A8C7 => TARGET PRG0_loc_A8C7"),
    (0xA8C0, "\
PRG0:A8C0  A9 00         li  a, 0
PRG0:A8C2  85 88         st  a, [RAM_loc_0088 => WRITE RAM_loc_0088]
PRG0:A8C4  4C CF A8      jmp PRG0_loc_A8CF => TARGET PRG0_loc_A8CF"),
    (0xA8C7, "\
                    PRG0_loc_A8C7:
PRG0:A8C7  E6 8A         inc [RAM_loc_008A => READ+WRITE RAM_loc_008A]
PRG0:A8C9  D0 04         bne PRG0_loc_A8CF => TARGET PRG0_loc_A8CF"),
    (0xA8CB, "\
PRG0:A8CB  A9 01         li  a, 1
PRG0:A8CD  85 8A         st  a, [RAM_loc_008A => WRITE RAM_loc_008A]"),
    (0xA8CF, "\
                    PRG0_loc_A8CF:
PRG0:A8CF  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A8D1  29 0F         and a, 15
PRG0:A8D3  C9 01         cmp a, 1
PRG0:A8D5  F0 07         beq PRG0_loc_A8DE => TARGET PRG0_loc_A8DE"),
    (0xA8D7, "\
PRG0:A8D7  A9 00         li  a, 0
PRG0:A8D9  85 89         st  a, [RAM_loc_0089 => WRITE RAM_loc_0089]
PRG0:A8DB  4C E6 A8      jmp PRG0_loc_A8E6 => TARGET PRG0_loc_A8E6"),
    (0xA8DE, "\
                    PRG0_loc_A8DE:
PRG0:A8DE  E6 8B         inc [RAM_loc_008B => READ+WRITE RAM_loc_008B]
PRG0:A8E0  D0 04         bne PRG0_loc_A8E6 => TARGET PRG0_loc_A8E6"),
    (0xA8E2, "\
PRG0:A8E2  A9 01         li  a, 1
PRG0:A8E4  85 8B         st  a, [RAM_loc_008B => WRITE RAM_loc_008B]"),
    (0xA8E6, "\
                    PRG0_loc_A8E6:
PRG0:A8E6  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A8E8  29 02         and a, 2
PRG0:A8EA  F0 06         beq PRG0_loc_A8F2 => TARGET PRG0_loc_A8F2"),
    (0xA8EC, "\
PRG0:A8EC  20 7F C4      jsr PRG0_loc_C47F => TARGET PRG0_loc_C47F"),
    (0xA8EF, "\
PRG0:A8EF  4C FB A8      jmp PRG0_loc_A8FB => TARGET PRG0_loc_A8FB"),
    (0xA8F2, "\
                    PRG0_loc_A8F2:
PRG0:A8F2  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A8F4  29 01         and a, 1
PRG0:A8F6  F0 03         beq PRG0_loc_A8FB => TARGET PRG0_loc_A8FB"),
    (0xA8F8, "\
PRG0:A8F8  20 EA C4      jsr PRG0_loc_C4EA => TARGET PRG0_loc_C4EA"),
    (0xA8FB, "\
                    PRG0_loc_A8FB:
PRG0:A8FB  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A8FD  29 08         and a, 8
PRG0:A8FF  F0 06         beq PRG0_loc_A907 => TARGET PRG0_loc_A907"),
    (0xA901, "\
PRG0:A901  20 6D C5      jsr PRG0_loc_C56D => TARGET PRG0_loc_C56D"),
    (0xA904, "\
PRG0:A904  4C 10 A9      jmp PRG0_loc_A910 => TARGET PRG0_loc_A910"),
    (0xA907, "\
                    PRG0_loc_A907:
PRG0:A907  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:A909  29 04         and a, 4
PRG0:A90B  F0 03         beq PRG0_loc_A910 => TARGET PRG0_loc_A910"),
    (0xA90D, "\
PRG0:A90D  20 C8 C5      jsr PRG0_loc_C5C8 => TARGET PRG0_loc_C5C8"),
    (0xA910, "\
                    PRG0_loc_A910:
PRG0:A910  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:A912  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:A914  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:A916  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xA919, "\
PRG0:A919  20 08 C7      jsr PRG0_loc_C708 => TARGET PRG0_loc_C708"),
    (0xA91C, "\
PRG0:A91C  60            rts "),
    (0xA91D, "\
                    PRG0_loc_A91D:
PRG0:A91D  A5 5B         ld  a, [RAM_loc_005B => READ RAM_loc_005B]
PRG0:A91F  F0 24         beq PRG0_loc_A945 => TARGET PRG0_loc_A945"),
    (0xA921, "\
PRG0:A921  C6 5C         dec [RAM_loc_005C => READ+WRITE RAM_loc_005C]
PRG0:A923  D0 20         bne PRG0_loc_A945 => TARGET PRG0_loc_A945"),
    (0xA925, "\
PRG0:A925  A9 02         li  a, 2
PRG0:A927  85 5C         st  a, [RAM_loc_005C => WRITE RAM_loc_005C]
PRG0:A929  A6 59         ld  x, [RAM_loc_0059 => READ RAM_loc_0059]
PRG0:A92B  A4 5A         ld  y, [RAM_loc_005A => READ RAM_loc_005A]
PRG0:A92D  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xA930, "\
PRG0:A930  C9 01         cmp a, 1
PRG0:A932  D0 08         bne PRG0_loc_A93C => TARGET PRG0_loc_A93C"),
    (0xA934, "\
PRG0:A934  A9 02         li  a, 2
PRG0:A936  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xA939, "\
PRG0:A939  4C 45 A9      jmp PRG0_loc_A945 => TARGET PRG0_loc_A945"),
    (0xA93C, "\
                    PRG0_loc_A93C:
PRG0:A93C  C9 02         cmp a, 2
PRG0:A93E  D0 05         bne PRG0_loc_A945 => TARGET PRG0_loc_A945"),
    (0xA940, "\
PRG0:A940  A9 01         li  a, 1
PRG0:A942  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xA945, "\
                    PRG0_loc_A945:
PRG0:A945  60            rts "),
    (0xA946, "\
                    PRG0_loc_A946:
PRG0:A946  A5 B4         ld  a, [RAM_loc_00B4 => READ RAM_loc_00B4]
PRG0:A948  F0 01         beq PRG0_loc_A94B => TARGET PRG0_loc_A94B"),
    (0xA94A, "\
PRG0:A94A  60            rts "),
    (0xA94B, "\
                    PRG0_loc_A94B:
PRG0:A94B  A2 00         li  x, 0"),
    (0xA94D, "\
                    PRG0_loc_A94D:
PRG0:A94D  B5 E0         ld  a, [RAM_loc_00E0 + x]
PRG0:A94F  F0 08         beq PRG0_loc_A959 => TARGET PRG0_loc_A959"),
    (0xA951, "\
PRG0:A951  E8            inc x
PRG0:A952  E0 05         cmp x, 5
PRG0:A954  90 F7         bcc PRG0_loc_A94D => TARGET PRG0_loc_A94D"),
    (0xA956, "\
PRG0:A956  4C F7 A9      jmp PRG0_loc_A9F7 => TARGET PRG0_loc_A9F7"),
    (0xA959, "\
                    PRG0_loc_A959:
PRG0:A959  A9 F7         li  a, 0xF7
PRG0:A95B  95 E0         st  a, [RAM_loc_00E0 + x]
PRG0:A95D  A5 56         ld  a, [RAM_loc_0056 => READ RAM_loc_0056]
PRG0:A95F  C9 46         cmp a, 0x46
PRG0:A961  90 1C         bcc PRG0_loc_A97F => TARGET PRG0_loc_A97F"),
    (0xA963, "\
PRG0:A963  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:A965  18            clr c
PRG0:A966  69 04         adc a, 4
PRG0:A968  9D E5 00      st  a, [RAM_loc_00E5 + x]
PRG0:A96B  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:A96D  69 00         adc a, 0
PRG0:A96F  9D EA 00      st  a, [RAM_loc_00EA + x]
PRG0:A972  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:A974  18            clr c
PRG0:A975  69 0A         adc a, 10
PRG0:A977  9D EF 00      st  a, [RAM_loc_00EF + x]
PRG0:A97A  A9 06         li  a, 6
PRG0:A97C  4C DA A9      jmp PRG0_loc_A9DA => TARGET PRG0_loc_A9DA"),
    (0xA97F, "\
                    PRG0_loc_A97F:
PRG0:A97F  C9 43         cmp a, 0x43
PRG0:A981  90 1C         bcc PRG0_loc_A99F => TARGET PRG0_loc_A99F"),
    (0xA983, "\
PRG0:A983  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:A985  18            clr c
PRG0:A986  69 04         adc a, 4
PRG0:A988  9D E5 00      st  a, [RAM_loc_00E5 => WRITE RAM_loc_00E5 + x]
PRG0:A98B  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:A98D  69 00         adc a, 0
PRG0:A98F  9D EA 00      st  a, [RAM_loc_00EA => WRITE RAM_loc_00EA + x]
PRG0:A992  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:A994  38            set c
PRG0:A995  E9 02         sbc a, 2
PRG0:A997  9D EF 00      st  a, [RAM_loc_00EF => WRITE RAM_loc_00EF + x]
PRG0:A99A  A9 03         li  a, 3
PRG0:A99C  4C DA A9      jmp PRG0_loc_A9DA => TARGET PRG0_loc_A9DA"),
    (0xA99F, "\
                    PRG0_loc_A99F:
PRG0:A99F  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:A9A1  29 40         and a, 0x40
PRG0:A9A3  F0 1C         beq PRG0_loc_A9C1 => TARGET PRG0_loc_A9C1"),
    (0xA9A5, "\
PRG0:A9A5  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:A9A7  38            set c
PRG0:A9A8  E9 02         sbc a, 2
PRG0:A9AA  9D E5 00      st  a, [RAM_loc_00E5 => WRITE RAM_loc_00E5 + x]
PRG0:A9AD  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:A9AF  E9 00         sbc a, 0
PRG0:A9B1  9D EA 00      st  a, [RAM_loc_00EA => WRITE RAM_loc_00EA + x]
PRG0:A9B4  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:A9B6  18            clr c
PRG0:A9B7  69 04         adc a, 4
PRG0:A9B9  9D EF 00      st  a, [RAM_loc_00EF => WRITE RAM_loc_00EF + x]
PRG0:A9BC  A9 09         li  a, 9
PRG0:A9BE  4C DA A9      jmp PRG0_loc_A9DA => TARGET PRG0_loc_A9DA"),
    (0xA9C1, "\
                    PRG0_loc_A9C1:
PRG0:A9C1  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:A9C3  18            clr c
PRG0:A9C4  69 0A         adc a, 10
PRG0:A9C6  9D E5 00      st  a, [RAM_loc_00E5 => WRITE RAM_loc_00E5 + x]
PRG0:A9C9  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:A9CB  69 00         adc a, 0
PRG0:A9CD  9D EA 00      st  a, [RAM_loc_00EA => WRITE RAM_loc_00EA + x]
PRG0:A9D0  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:A9D2  18            clr c
PRG0:A9D3  69 04         adc a, 4
PRG0:A9D5  9D EF 00      st  a, [RAM_loc_00EF => WRITE RAM_loc_00EF + x]
PRG0:A9D8  A9 00         li  a, 0"),
    (0xA9DA, "\
                    PRG0_loc_A9DA:
PRG0:A9DA  9D F4 00      st  a, [RAM_loc_00F4 + x]
PRG0:A9DD  A5 45         ld  a, [RAM_loc_0045 => READ RAM_loc_0045]
PRG0:A9DF  C9 20         cmp a, 0x20
PRG0:A9E1  90 02         bcc PRG0_loc_A9E5 => TARGET PRG0_loc_A9E5"),
    (0xA9E3, "\
PRG0:A9E3  A9 1F         li  a, 0x1F"),
    (0xA9E5, "\
                    PRG0_loc_A9E5:
PRG0:A9E5  0A            shl a
PRG0:A9E6  0A            shl a
PRG0:A9E7  0A            shl a
PRG0:A9E8  18            clr c
PRG0:A9E9  69 01         adc a, 1
PRG0:A9EB  9D F9 00      st  a, [RAM_loc_00F9 + x]
PRG0:A9EE  A9 04         li  a, 4
PRG0:A9F0  85 B4         st  a, [RAM_loc_00B4 => WRITE RAM_loc_00B4]
PRG0:A9F2  E6 47         inc [RAM_loc_0047 => READ+WRITE RAM_loc_0047]
PRG0:A9F4  20 E1 A6      jsr PRG0_loc_A6E1 => TARGET PRG0_loc_A6E1"),
    (0xA9F7, "\
                    PRG0_loc_A9F7:
PRG0:A9F7  60            rts "),
    (0xA9F8, "\
                    PRG0_loc_A9F8:
PRG0:A9F8  A5 B4         ld  a, [RAM_loc_00B4 => READ RAM_loc_00B4]
PRG0:A9FA  F0 02         beq PRG0_loc_A9FE => TARGET PRG0_loc_A9FE"),
    (0xA9FC, "\
PRG0:A9FC  C6 B4         dec [RAM_loc_00B4 => READ+WRITE RAM_loc_00B4]"),
    (0xA9FE, "\
                    PRG0_loc_A9FE:
PRG0:A9FE  A2 00         li  x, 0"),
    (0xAA00, "\
                    PRG0_loc_AA00:
PRG0:AA00  B5 E0         ld  a, [RAM_loc_00E0 + x]
PRG0:AA02  D0 1A         bne PRG0_loc_AA1E => TARGET PRG0_loc_AA1E"),
    (0xAA04, "\
                    PRG0_loc_AA04:
PRG0:AA04  8A            mov a, x
PRG0:AA05  18            clr c
PRG0:AA06  69 3A         adc a, 0x3A
PRG0:AA08  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:AA0A  0A            shl a
PRG0:AA0B  0A            shl a
PRG0:AA0C  D0 04         bne PRG0_loc_AA12 => TARGET PRG0_loc_AA12"),
    (0xAA0E, "\
PRG0:AA0E  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:AA10  0A            shl a
PRG0:AA11  0A            shl a"),
    (0xAA12, "\
                    PRG0_loc_AA12:
PRG0:AA12  A8            mov y, a
PRG0:AA13  A9 F8         li  a, 0xF8
PRG0:AA15  99 00 02      st  a, [RAM_loc_0200 + y]"),
    (0xAA18, "\
                    PRG0_loc_AA18:
PRG0:AA18  E8            inc x
PRG0:AA19  E0 05         cmp x, 5
PRG0:AA1B  90 E3         bcc PRG0_loc_AA00 => TARGET PRG0_loc_AA00"),
    (0xAA1D, "\
PRG0:AA1D  60            rts "),
    (0xAA1E, "\
                    PRG0_loc_AA1E:
PRG0:AA1E  DE F9 00      dec [RAM_loc_00F9 + x]
PRG0:AA21  D0 09         bne PRG0_loc_AA2C => TARGET PRG0_loc_AA2C"),
    (0xAA23, "\
                    PRG0_loc_AA23:
PRG0:AA23  A9 00         li  a, 0
PRG0:AA25  95 E0         st  a, [RAM_loc_00E0 + x]
PRG0:AA27  C6 47         dec [RAM_loc_0047 => READ+WRITE RAM_loc_0047]
PRG0:AA29  4C 04 AA      jmp PRG0_loc_AA04 => TARGET PRG0_loc_AA04"),
    (0xAA2C, "\
                    PRG0_loc_AA2C:
PRG0:AA2C  C9 F7         cmp a, 0xF7
PRG0:AA2E  F0 05         beq PRG0_loc_AA35 => TARGET PRG0_loc_AA35"),
    (0xAA30, "\
PRG0:AA30  A9 F7         li  a, 0xF7
PRG0:AA32  4C 37 AA      jmp PRG0_loc_AA37 => TARGET PRG0_loc_AA37"),
    (0xAA35, "\
                    PRG0_loc_AA35:
PRG0:AA35  A9 F9         li  a, 0xF9"),
    (0xAA37, "\
                    PRG0_loc_AA37:
PRG0:AA37  95 E0         st  a, [RAM_loc_00E0 => WRITE RAM_loc_00E0 + x]
PRG0:AA39  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:AA3C  85 C1         st  a, [RAM_loc_00C1 => WRITE RAM_loc_00C1]
PRG0:AA3E  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AA41  85 C2         st  a, [RAM_loc_00C2 => WRITE RAM_loc_00C2]
PRG0:AA43  BD EF 00      ld  a, [RAM_loc_00EF + x]
PRG0:AA46  85 C3         st  a, [RAM_loc_00C3 => WRITE RAM_loc_00C3]
PRG0:AA48  BD F4 00      ld  a, [RAM_loc_00F4 + x]
PRG0:AA4B  C9 06         cmp a, 6
PRG0:AA4D  B0 34         bcs PRG0_loc_AA83 => TARGET PRG0_loc_AA83"),
    (0xAA4F, "\
PRG0:AA4F  C9 03         cmp a, 3
PRG0:AA51  B0 20         bcs PRG0_loc_AA73 => TARGET PRG0_loc_AA73"),
    (0xAA53, "\
PRG0:AA53  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:AA56  C9 F9         cmp a, 0xF9
PRG0:AA58  90 08         bcc PRG0_loc_AA62 => TARGET PRG0_loc_AA62"),
    (0xAA5A, "\
PRG0:AA5A  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AA5D  D0 C4         bne PRG0_loc_AA23 => TARGET PRG0_loc_AA23"),
    (0xAA5F, "\
PRG0:AA5F  BD E5 00      ld  a, [RAM_loc_00E5 + x]"),
    (0xAA62, "\
                    PRG0_loc_AA62:
PRG0:AA62  18            clr c
PRG0:AA63  69 02         adc a, 2
PRG0:AA65  9D E5 00      st  a, [RAM_loc_00E5 => WRITE RAM_loc_00E5 + x]
PRG0:AA68  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AA6B  69 00         adc a, 0
PRG0:AA6D  9D EA 00      st  a, [RAM_loc_00EA => WRITE RAM_loc_00EA + x]
PRG0:AA70  4C B4 AA      jmp PRG0_loc_AAB4 => TARGET PRG0_loc_AAB4"),
    (0xAA73, "\
                    PRG0_loc_AA73:
PRG0:AA73  BD EF 00      ld  a, [RAM_loc_00EF + x]
PRG0:AA76  C9 20         cmp a, 0x20
PRG0:AA78  90 A9         bcc PRG0_loc_AA23 => TARGET PRG0_loc_AA23"),
    (0xAA7A, "\
PRG0:AA7A  38            set c
PRG0:AA7B  E9 02         sbc a, 2
PRG0:AA7D  9D EF 00      st  a, [RAM_loc_00EF => WRITE RAM_loc_00EF + x]
PRG0:AA80  4C B4 AA      jmp PRG0_loc_AAB4 => TARGET PRG0_loc_AAB4"),
    (0xAA83, "\
                    PRG0_loc_AA83:
PRG0:AA83  C9 09         cmp a, 9
PRG0:AA85  B0 10         bcs PRG0_loc_AA97 => TARGET PRG0_loc_AA97"),
    (0xAA87, "\
PRG0:AA87  BD EF 00      ld  a, [RAM_loc_00EF + x]
PRG0:AA8A  C9 EC         cmp a, 0xEC
PRG0:AA8C  B0 95         bcs PRG0_loc_AA23 => TARGET PRG0_loc_AA23"),
    (0xAA8E, "\
PRG0:AA8E  18            clr c
PRG0:AA8F  69 02         adc a, 2
PRG0:AA91  9D EF 00      st  a, [RAM_loc_00EF => WRITE RAM_loc_00EF + x]
PRG0:AA94  4C B4 AA      jmp PRG0_loc_AAB4 => TARGET PRG0_loc_AAB4"),
    (0xAA97, "\
                    PRG0_loc_AA97:
PRG0:AA97  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:AA9A  C9 02         cmp a, 2
PRG0:AA9C  B0 08         bcs PRG0_loc_AAA6 => TARGET PRG0_loc_AAA6"),
    (0xAA9E, "\
PRG0:AA9E  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AAA1  F0 38         beq PRG0_loc_AADB => TARGET PRG0_loc_AADB"),
    (0xAAA3, "\
PRG0:AAA3  BD E5 00      ld  a, [RAM_loc_00E5 + x]"),
    (0xAAA6, "\
                    PRG0_loc_AAA6:
PRG0:AAA6  38            set c
PRG0:AAA7  E9 02         sbc a, 2
PRG0:AAA9  9D E5 00      st  a, [RAM_loc_00E5 => WRITE RAM_loc_00E5 + x]
PRG0:AAAC  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AAAF  E9 00         sbc a, 0
PRG0:AAB1  9D EA 00      st  a, [RAM_loc_00EA => WRITE RAM_loc_00EA + x]"),
    (0xAAB4, "\
                    PRG0_loc_AAB4:
PRG0:AAB4  8A            mov a, x
PRG0:AAB5  48            psh a
PRG0:AAB6  A9 00         li  a, 0
PRG0:AAB8  85 1F         st  a, [RAM_loc_001F => WRITE RAM_loc_001F]
PRG0:AABA  85 B7         st  a, [RAM_loc_00B7 => WRITE RAM_loc_00B7]
PRG0:AABC  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:AABF  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:AAC1  BC EF 00      ld  y, [RAM_loc_00EF + x]
PRG0:AAC4  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AAC7  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AAC9  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xAACC, "\
PRG0:AACC  20 5F AB      jsr PRG0_loc_AB5F => TARGET PRG0_loc_AB5F"),
    (0xAACF, "\
PRG0:AACF  68            pul a
PRG0:AAD0  AA            mov x, a
PRG0:AAD1  48            psh a
PRG0:AAD2  20 EB AB      jsr PRG0_loc_ABEB => TARGET PRG0_loc_ABEB"),
    (0xAAD5, "\
PRG0:AAD5  68            pul a
PRG0:AAD6  AA            mov x, a
PRG0:AAD7  A5 1F         ld  a, [RAM_loc_001F => READ RAM_loc_001F]
PRG0:AAD9  F0 03         beq PRG0_loc_AADE => TARGET PRG0_loc_AADE"),
    (0xAADB, "\
                    PRG0_loc_AADB:
PRG0:AADB  4C 23 AA      jmp PRG0_loc_AA23 => TARGET PRG0_loc_AA23"),
    (0xAADE, "\
                    PRG0_loc_AADE:
PRG0:AADE  A5 B7         ld  a, [RAM_loc_00B7 => READ RAM_loc_00B7]
PRG0:AAE0  F0 35         beq PRG0_loc_AB17 => TARGET PRG0_loc_AB17"),
    (0xAAE2, "\
PRG0:AAE2  A5 C1         ld  a, [RAM_loc_00C1 => READ RAM_loc_00C1]
PRG0:AAE4  9D E5 00      st  a, [RAM_loc_00E5 + x]
PRG0:AAE7  A5 C2         ld  a, [RAM_loc_00C2 => READ RAM_loc_00C2]
PRG0:AAE9  9D EA 00      st  a, [RAM_loc_00EA + x]
PRG0:AAEC  A5 C3         ld  a, [RAM_loc_00C3 => READ RAM_loc_00C3]
PRG0:AAEE  9D EF 00      st  a, [RAM_loc_00EF + x]
PRG0:AAF1  BD F4 00      ld  a, [RAM_loc_00F4 + x]
PRG0:AAF4  C9 06         cmp a, 6
PRG0:AAF6  B0 0E         bcs PRG0_loc_AB06 => TARGET PRG0_loc_AB06"),
    (0xAAF8, "\
PRG0:AAF8  C9 03         cmp a, 3
PRG0:AAFA  B0 05         bcs PRG0_loc_AB01 => TARGET PRG0_loc_AB01"),
    (0xAAFC, "\
PRG0:AAFC  A9 09         li  a, 9
PRG0:AAFE  4C 11 AB      jmp PRG0_loc_AB11 => TARGET PRG0_loc_AB11"),
    (0xAB01, "\
                    PRG0_loc_AB01:
PRG0:AB01  A9 06         li  a, 6
PRG0:AB03  4C 11 AB      jmp PRG0_loc_AB11 => TARGET PRG0_loc_AB11"),
    (0xAB06, "\
                    PRG0_loc_AB06:
PRG0:AB06  C9 09         cmp a, 9
PRG0:AB08  B0 05         bcs PRG0_loc_AB0F => TARGET PRG0_loc_AB0F"),
    (0xAB0A, "\
PRG0:AB0A  A9 03         li  a, 3
PRG0:AB0C  4C 11 AB      jmp PRG0_loc_AB11 => TARGET PRG0_loc_AB11"),
    (0xAB0F, "\
                    PRG0_loc_AB0F:
PRG0:AB0F  A9 00         li  a, 0"),
    (0xAB11, "\
                    PRG0_loc_AB11:
PRG0:AB11  9D F4 00      st  a, [RAM_loc_00F4 + x]
PRG0:AB14  20 CD A6      jsr PRG0_loc_A6CD => TARGET PRG0_loc_A6CD"),
    (0xAB17, "\
                    PRG0_loc_AB17:
PRG0:AB17  8A            mov a, x
PRG0:AB18  18            clr c
PRG0:AB19  69 3A         adc a, 0x3A
PRG0:AB1B  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:AB1D  0A            shl a
PRG0:AB1E  0A            shl a
PRG0:AB1F  D0 04         bne PRG0_loc_AB25 => TARGET PRG0_loc_AB25"),
    (0xAB21, "\
PRG0:AB21  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:AB23  0A            shl a
PRG0:AB24  0A            shl a"),
    (0xAB25, "\
                    PRG0_loc_AB25:
PRG0:AB25  A8            mov y, a
PRG0:AB26  B5 E0         ld  a, [RAM_loc_00E0 + x]
PRG0:AB28  99 01 02      st  a, [RAM_loc_0201 + y]
PRG0:AB2B  A9 03         li  a, 3
PRG0:AB2D  99 02 02      st  a, [RAM_loc_0202 + y]
PRG0:AB30  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:AB32  29 01         and a, 1
PRG0:AB34  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:AB36  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:AB39  38            set c
PRG0:AB3A  E5 10         sbc a, [RAM_loc_0010 => READ RAM_loc_0010]
PRG0:AB3C  48            psh a
PRG0:AB3D  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AB40  E5 06         sbc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:AB42  90 12         bcc PRG0_loc_AB56 => TARGET PRG0_loc_AB56"),
    (0xAB44, "\
PRG0:AB44  D0 10         bne PRG0_loc_AB56 => TARGET PRG0_loc_AB56"),
    (0xAB46, "\
PRG0:AB46  68            pul a
PRG0:AB47  99 03 02      st  a, [RAM_loc_0203 + y]
PRG0:AB4A  BD EF 00      ld  a, [RAM_loc_00EF + x]
PRG0:AB4D  38            set c
PRG0:AB4E  E9 01         sbc a, 1
PRG0:AB50  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:AB53  4C 18 AA      jmp PRG0_loc_AA18 => TARGET PRG0_loc_AA18"),
    (0xAB56, "\
                    PRG0_loc_AB56:
PRG0:AB56  68            pul a
PRG0:AB57  A9 F8         li  a, 0xF8
PRG0:AB59  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:AB5C  4C 18 AA      jmp PRG0_loc_AA18 => TARGET PRG0_loc_AA18"),
    (0xAB5F, "\
                    PRG0_loc_AB5F:
PRG0:AB5F  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:AB61  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:AB63  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:AB65  C9 0C         cmp a, 12
PRG0:AB67  90 06         bcc PRG0_loc_AB6F => TARGET PRG0_loc_AB6F"),
    (0xAB69, "\
PRG0:AB69  D0 03         bne PRG0_loc_AB6E => TARGET PRG0_loc_AB6E"),
    (0xAB6B, "\
PRG0:AB6B  20 73 AB      jsr PRG0_loc_AB73 => TARGET PRG0_loc_AB73"),
    (0xAB6E, "\
                    PRG0_loc_AB6E:
PRG0:AB6E  C8            inc y"),
    (0xAB6F, "\
                    PRG0_loc_AB6F:
PRG0:AB6F  20 73 AB      jsr PRG0_loc_AB73 => TARGET PRG0_loc_AB73"),
    (0xAB72, "\
PRG0:AB72  60            rts "),
    (0xAB73, "\
                    PRG0_loc_AB73:
PRG0:AB73  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:AB75  C9 0C         cmp a, 12
PRG0:AB77  90 0B         bcc PRG0_loc_AB84 => TARGET PRG0_loc_AB84"),
    (0xAB79, "\
PRG0:AB79  D0 03         bne PRG0_loc_AB7E => TARGET PRG0_loc_AB7E"),
    (0xAB7B, "\
PRG0:AB7B  20 88 AB      jsr PRG0_loc_AB88 => TARGET PRG0_loc_AB88"),
    (0xAB7E, "\
                    PRG0_loc_AB7E:
PRG0:AB7E  E8            inc x
PRG0:AB7F  20 88 AB      jsr PRG0_loc_AB88 => TARGET PRG0_loc_AB88"),
    (0xAB82, "\
PRG0:AB82  CA            dec x
PRG0:AB83  60            rts "),
    (0xAB84, "\
                    PRG0_loc_AB84:
PRG0:AB84  20 88 AB      jsr PRG0_loc_AB88 => TARGET PRG0_loc_AB88"),
    (0xAB87, "\
                    PRG0_loc_AB87:
PRG0:AB87  60            rts "),
    (0xAB88, "\
                    PRG0_loc_AB88:
PRG0:AB88  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xAB8B, "\
PRG0:AB8B  C9 3E         cmp a, 0x3E
PRG0:AB8D  B0 F8         bcs PRG0_loc_AB87 => TARGET PRG0_loc_AB87"),
    (0xAB8F, "\
PRG0:AB8F  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:AB91  48            psh a
PRG0:AB92  0A            shl a
PRG0:AB93  AA            mov x, a
PRG0:AB94  BD 13 85      ld  a, [PRG0_loc_8513 + x]
PRG0:AB97  85 04         st  a, [RAM_loc_0004 => WRITE RAM_loc_0004]
PRG0:AB99  BD 14 85      ld  a, [PRG0_loc_8514 + x]
PRG0:AB9C  85 05         st  a, [RAM_loc_0005 => WRITE RAM_loc_0005]
PRG0:AB9E  68            pul a
PRG0:AB9F  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:ABA1  6C 04 00      jmp [RAM_loc_0004 => READ RAM_loc_0004]"),
    (0xABA4, "\
PRG0:ABA4 [71 unexplored byte(s)]
PRG0:ABA4 20 2A AF A9 06 20 05 AF 4C E6 AB 20 DD B1 A9 05
PRG0:ABB4 20 3D B2 20 A5 A6 4C E3 AB A9 FF 85 B7 4C EA AB
PRG0:ABC4 A9 1A 4C D5 AB A9 1B 4C D5 AB A9 2A 4C D5 AB A9
PRG0:ABD4 2B 20 33 CC 4C E6 AB 84 0C A0 00 91 0A A4 0C 20
PRG0:ABE4 5F B2 A9 FF 85 1F 60"),
    (0xABEB, "\
                    PRG0_loc_ABEB:
PRG0:ABEB  BD EF 00      ld  a, [RAM_loc_00EF + x]
PRG0:ABEE  38            set c
PRG0:ABEF  E9 0A         sbc a, 10
PRG0:ABF1  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:ABF3  18            clr c
PRG0:ABF4  69 0D         adc a, 13
PRG0:ABF6  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:ABF8  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:ABFB  38            set c
PRG0:ABFC  E9 0A         sbc a, 10
PRG0:ABFE  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:AC00  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AC03  E9 00         sbc a, 0
PRG0:AC05  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:AC07  BD E5 00      ld  a, [RAM_loc_00E5 + x]
PRG0:AC0A  18            clr c
PRG0:AC0B  69 03         adc a, 3
PRG0:AC0D  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:AC0F  BD EA 00      ld  a, [RAM_loc_00EA + x]
PRG0:AC12  69 00         adc a, 0
PRG0:AC14  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:AC16  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:AC18  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:AC1A  90 25         bcc PRG0_loc_AC41 => TARGET PRG0_loc_AC41"),
    (0xAC1C, "\
PRG0:AC1C  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:AC1E  B0 21         bcs PRG0_loc_AC41 => TARGET PRG0_loc_AC41"),
    (0xAC20, "\
PRG0:AC20  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:AC22  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:AC24  90 1B         bcc PRG0_loc_AC41 => TARGET PRG0_loc_AC41"),
    (0xAC26, "\
PRG0:AC26  D0 06         bne PRG0_loc_AC2E => TARGET PRG0_loc_AC2E"),
    (0xAC28, "\
PRG0:AC28  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:AC2A  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:AC2C  90 13         bcc PRG0_loc_AC41 => TARGET PRG0_loc_AC41"),
    (0xAC2E, "\
                    PRG0_loc_AC2E:
PRG0:AC2E  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:AC30  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:AC32  90 08         bcc PRG0_loc_AC3C => TARGET PRG0_loc_AC3C"),
    (0xAC34, "\
PRG0:AC34  D0 0B         bne PRG0_loc_AC41 => TARGET PRG0_loc_AC41"),
    (0xAC36, "\
PRG0:AC36  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:AC38  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:AC3A  B0 05         bcs PRG0_loc_AC41 => TARGET PRG0_loc_AC41"),
    (0xAC3C, "\
                    PRG0_loc_AC3C:
PRG0:AC3C  A9 00         li  a, 0
PRG0:AC3E  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xAC41, "\
                    PRG0_loc_AC41:
PRG0:AC41  A2 00         li  x, 0"),
    (0xAC43, "\
                    PRG0_loc_AC43:
PRG0:AC43  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:AC46  D0 08         bne PRG0_loc_AC50 => TARGET PRG0_loc_AC50"),
    (0xAC48, "\
                    PRG0_loc_AC48:
PRG0:AC48  E8            inc x
PRG0:AC49  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:AC4B  90 F6         bcc PRG0_loc_AC43 => TARGET PRG0_loc_AC43"),
    (0xAC4D, "\
PRG0:AC4D  4C 9E AC      jmp PRG0_loc_AC9E => TARGET PRG0_loc_AC9E"),
    (0xAC50, "\
                    PRG0_loc_AC50:
PRG0:AC50  C9 18         cmp a, 0x18
PRG0:AC52  90 F4         bcc PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC54, "\
PRG0:AC54  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:AC57  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:AC59  90 ED         bcc PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC5B, "\
PRG0:AC5B  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:AC5D  B0 E9         bcs PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC5F, "\
PRG0:AC5F  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:AC62  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:AC64  90 E2         bcc PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC66, "\
PRG0:AC66  D0 07         bne PRG0_loc_AC6F => TARGET PRG0_loc_AC6F"),
    (0xAC68, "\
PRG0:AC68  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:AC6B  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:AC6D  90 D9         bcc PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC6F, "\
                    PRG0_loc_AC6F:
PRG0:AC6F  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:AC72  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:AC74  90 09         bcc PRG0_loc_AC7F => TARGET PRG0_loc_AC7F"),
    (0xAC76, "\
PRG0:AC76  D0 D0         bne PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC78, "\
PRG0:AC78  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:AC7B  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:AC7D  B0 C9         bcs PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC7F, "\
                    PRG0_loc_AC7F:
PRG0:AC7F  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:AC82  C9 23         cmp a, 0x23
PRG0:AC84  B0 C2         bcs PRG0_loc_AC48 => TARGET PRG0_loc_AC48"),
    (0xAC86, "\
PRG0:AC86  38            set c
PRG0:AC87  E9 18         sbc a, 0x18
PRG0:AC89  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:AC8B  48            psh a
PRG0:AC8C  0A            shl a
PRG0:AC8D  AA            mov x, a
PRG0:AC8E  BD 8F 85      ld  a, [PRG0_loc_858F + x]
PRG0:AC91  85 04         st  a, [RAM_loc_0004 => WRITE RAM_loc_0004]
PRG0:AC93  BD 90 85      ld  a, [PRG0_loc_8590 + x]
PRG0:AC96  85 05         st  a, [RAM_loc_0005 => WRITE RAM_loc_0005]
PRG0:AC98  68            pul a
PRG0:AC99  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AC9B  6C 04 00      jmp [RAM_loc_0004 => READ RAM_loc_0004]"),
    (0xAC9E, "\
                    PRG0_loc_AC9E:
PRG0:AC9E  A2 00         li  x, 0"),
    (0xACA0, "\
                    PRG0_loc_ACA0:
PRG0:ACA0  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:ACA3  D0 06         bne PRG0_loc_ACAB => TARGET PRG0_loc_ACAB"),
    (0xACA5, "\
                    PRG0_loc_ACA5:
PRG0:ACA5  E8            inc x
PRG0:ACA6  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:ACA8  90 F6         bcc PRG0_loc_ACA0 => TARGET PRG0_loc_ACA0"),
    (0xACAA, "\
PRG0:ACAA  60            rts "),
    (0xACAB, "\
                    PRG0_loc_ACAB:
PRG0:ACAB  C9 51         cmp a, 0x51
PRG0:ACAD  90 F6         bcc PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACAF, "\
PRG0:ACAF  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:ACB2  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:ACB4  90 EF         bcc PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACB6, "\
PRG0:ACB6  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:ACB8  B0 EB         bcs PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACBA, "\
PRG0:ACBA  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:ACBD  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:ACBF  90 E4         bcc PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACC1, "\
PRG0:ACC1  D0 07         bne PRG0_loc_ACCA => TARGET PRG0_loc_ACCA"),
    (0xACC3, "\
PRG0:ACC3  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:ACC6  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:ACC8  90 DB         bcc PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACCA, "\
                    PRG0_loc_ACCA:
PRG0:ACCA  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:ACCD  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:ACCF  90 09         bcc PRG0_loc_ACDA => TARGET PRG0_loc_ACDA"),
    (0xACD1, "\
PRG0:ACD1  D0 D2         bne PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACD3, "\
PRG0:ACD3  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:ACD6  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:ACD8  B0 CB         bcs PRG0_loc_ACA5 => TARGET PRG0_loc_ACA5"),
    (0xACDA, "\
                    PRG0_loc_ACDA:
PRG0:ACDA  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:ACDD  C9 87         cmp a, 0x87
PRG0:ACDF  B0 0F         bcs PRG0_loc_ACF0 => TARGET PRG0_loc_ACF0"),
    (0xACE1, "\
PRG0:ACE1  C9 6C         cmp a, 0x6C
PRG0:ACE3  B0 1A         bcs PRG0_loc_ACFF => TARGET PRG0_loc_ACFF"),
    (0xACE5, "\
PRG0:ACE5  C9 51         cmp a, 0x51
PRG0:ACE7  F0 1B         beq PRG0_loc_AD04 => TARGET PRG0_loc_AD04"),
    (0xACE9, "\
PRG0:ACE9  C9 5A         cmp a, 0x5A
PRG0:ACEB  F0 27         beq PRG0_loc_AD14 => TARGET PRG0_loc_AD14"),
    (0xACED, "\
PRG0:ACED  4C 38 AD      jmp PRG0_loc_AD38 => TARGET PRG0_loc_AD38"),
    (0xACF0, "\
                    PRG0_loc_ACF0:
PRG0:ACF0  C9 A5         cmp a, 0xA5
PRG0:ACF2  B0 3C         bcs PRG0_loc_AD30 => TARGET PRG0_loc_AD30"),
    (0xACF4, "\
PRG0:ACF4  C9 A2         cmp a, 0xA2
PRG0:ACF6  B0 29         bcs PRG0_loc_AD21 => TARGET PRG0_loc_AD21"),
    (0xACF8, "\
PRG0:ACF8  A9 FF         li  a, 0xFF
PRG0:ACFA  85 B7         st  a, [RAM_loc_00B7 => WRITE RAM_loc_00B7]
PRG0:ACFC  4C 03 AD      jmp PRG0_loc_AD03 => TARGET PRG0_loc_AD03"),
    (0xACFF, "\
                    PRG0_loc_ACFF:
PRG0:ACFF  A9 FF         li  a, 0xFF
PRG0:AD01  85 1F         st  a, [RAM_loc_001F => WRITE RAM_loc_001F]"),
    (0xAD03, "\
                    PRG0_loc_AD03:
PRG0:AD03  60            rts "),
    (0xAD04, "\
                    PRG0_loc_AD04:
PRG0:AD04  A9 5A         li  a, 0x5A
PRG0:AD06  9D 80 07      st  a, [RAM_loc_0780 => WRITE RAM_loc_0780 + x]
PRG0:AD09  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:AD0C  09 20         or  a, 0x20
PRG0:AD0E  9D C0 07      st  a, [RAM_loc_07C0 => WRITE RAM_loc_07C0 + x]
PRG0:AD11  4C 19 AD      jmp PRG0_loc_AD19 => TARGET PRG0_loc_AD19"),
    (0xAD14, "\
                    PRG0_loc_AD14:
PRG0:AD14  A9 63         li  a, 0x63
PRG0:AD16  9D 80 07      st  a, [RAM_loc_0780 => WRITE RAM_loc_0780 + x]"),
    (0xAD19, "\
                    PRG0_loc_AD19:
PRG0:AD19  A9 06         li  a, 6
PRG0:AD1B  9D E0 07      st  a, [RAM_loc_07E0 => WRITE RAM_loc_07E0 + x]
PRG0:AD1E  4C FF AC      jmp PRG0_loc_ACFF => TARGET PRG0_loc_ACFF"),
    (0xAD21, "\
                    PRG0_loc_AD21:
PRG0:AD21  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:AD24  29 20         and a, 0x20
PRG0:AD26  D0 D7         bne PRG0_loc_ACFF => TARGET PRG0_loc_ACFF"),
    (0xAD28, "\
PRG0:AD28  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:AD2B  09 20         or  a, 0x20
PRG0:AD2D  9D C0 07      st  a, [RAM_loc_07C0 => WRITE RAM_loc_07C0 + x]"),
    (0xAD30, "\
                    PRG0_loc_AD30:
PRG0:AD30  A9 1E         li  a, 0x1E
PRG0:AD32  9D E0 07      st  a, [RAM_loc_07E0 => WRITE RAM_loc_07E0 + x]
PRG0:AD35  4C FF AC      jmp PRG0_loc_ACFF => TARGET PRG0_loc_ACFF"),
    (0xAD38, "\
                    PRG0_loc_AD38:
PRG0:AD38  A9 02         li  a, 2
PRG0:AD3A  20 70 B9      jsr PRG0_loc_B970 => TARGET PRG0_loc_B970"),
    (0xAD3D, "\
PRG0:AD3D  20 B9 A6      jsr PRG0_loc_A6B9 => TARGET PRG0_loc_A6B9"),
    (0xAD40, "\
PRG0:AD40  4C FF AC      jmp PRG0_loc_ACFF => TARGET PRG0_loc_ACFF"),
    (0xAD43, "\
PRG0:AD43 [115 unexplored byte(s)]
PRG0:AD43 8A 48 BD CC 06 48 BC B1 06 BD 96 06 48 BD 7B 06
PRG0:AD53 AA 68 20 2B CA A6 08 A4 09 68 C9 06 F0 16 90 0A
PRG0:AD63 A5 06 C9 09 90 15 E8 4C 7E AD A5 06 C9 08 90 0B
PRG0:AD73 E8 4C 7E AD A5 07 C9 08 90 01 C8 A9 06 20 05 AF
PRG0:AD83 68 AA A9 05 9D CC 06 A8 B9 66 84 9D 60 06 B9 67
PRG0:AD93 84 9D E7 06 20 A5 A6 4C B1 AD A9 1A 4C A4 AD A9
PRG0:ADA3 1B 9D 60 06 4C B1 AD A9 FF 85 B7 4C B5 AD A9 FF
PRG0:ADB3 85 1F 60"),
    (0xADB6, "\
                    PRG0_loc_ADB6:
PRG0:ADB6  A2 00         li  x, 0"),
    (0xADB8, "\
                    PRG0_loc_ADB8:
PRG0:ADB8  BD 00 06      ld  a, [RAM_loc_0600 + x]
PRG0:ADBB  F0 08         beq PRG0_loc_ADC5 => TARGET PRG0_loc_ADC5"),
    (0xADBD, "\
PRG0:ADBD  E8            inc x
PRG0:ADBE  E0 20         cmp x, 0x20
PRG0:ADC0  B0 5E         bcs PRG0_loc_AE20 => TARGET PRG0_loc_AE20"),
    (0xADC2, "\
PRG0:ADC2  4C B8 AD      jmp PRG0_loc_ADB8 => TARGET PRG0_loc_ADB8"),
    (0xADC5, "\
                    PRG0_loc_ADC5:
PRG0:ADC5  8A            mov a, x
PRG0:ADC6  48            psh a
PRG0:ADC7  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:ADC9  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:ADCB  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:ADCD  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xADD0, "\
PRG0:ADD0  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:ADD2  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:ADD4  C9 08         cmp a, 8
PRG0:ADD6  90 09         bcc PRG0_loc_ADE1 => TARGET PRG0_loc_ADE1"),
    (0xADD8, "\
PRG0:ADD8  D0 06         bne PRG0_loc_ADE0 => TARGET PRG0_loc_ADE0"),
    (0xADDA, "\
PRG0:ADDA  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:ADDC  29 40         and a, 0x40
PRG0:ADDE  F0 01         beq PRG0_loc_ADE1 => TARGET PRG0_loc_ADE1"),
    (0xADE0, "\
                    PRG0_loc_ADE0:
PRG0:ADE0  E8            inc x"),
    (0xADE1, "\
                    PRG0_loc_ADE1:
PRG0:ADE1  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:ADE3  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:ADE5  C9 08         cmp a, 8
PRG0:ADE7  90 09         bcc PRG0_loc_ADF2 => TARGET PRG0_loc_ADF2"),
    (0xADE9, "\
PRG0:ADE9  D0 06         bne PRG0_loc_ADF1 => TARGET PRG0_loc_ADF1"),
    (0xADEB, "\
PRG0:ADEB  A5 56         ld  a, [RAM_loc_0056 => READ RAM_loc_0056]
PRG0:ADED  C9 46         cmp a, 0x46
PRG0:ADEF  B0 01         bcs PRG0_loc_ADF2 => TARGET PRG0_loc_ADF2"),
    (0xADF1, "\
                    PRG0_loc_ADF1:
PRG0:ADF1  C8            inc y"),
    (0xADF2, "\
                    PRG0_loc_ADF2:
PRG0:ADF2  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xADF5, "\
PRG0:ADF5  C9 03         cmp a, 3
PRG0:ADF7  B0 28         bcs PRG0_loc_AE21 => TARGET PRG0_loc_AE21"),
    (0xADF9, "\
PRG0:ADF9  20 23 AE      jsr PRG0_loc_AE23 => TARGET PRG0_loc_AE23"),
    (0xADFC, "\
PRG0:ADFC  B0 23         bcs PRG0_loc_AE21 => TARGET PRG0_loc_AE21"),
    (0xADFE, "\
PRG0:ADFE  A9 27         li  a, 0x27
PRG0:AE00  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xAE03, "\
PRG0:AE03  20 9C B2      jsr PRG0_loc_B29C => TARGET PRG0_loc_B29C"),
    (0xAE06, "\
PRG0:AE06  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:AE08  68            pul a
PRG0:AE09  AA            mov x, a
PRG0:AE0A  A9 F5         li  a, 0xF5
PRG0:AE0C  9D 00 06      st  a, [RAM_loc_0600 + x]
PRG0:AE0F  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AE11  9D 20 06      st  a, [RAM_loc_0620 + x]
PRG0:AE14  98            mov a, y
PRG0:AE15  9D 40 06      st  a, [RAM_loc_0640 + x]
PRG0:AE18  C6 3E         dec [RAM_loc_003E => READ+WRITE RAM_loc_003E]
PRG0:AE1A  20 C0 CF      jsr PRG0_loc_CFC0 => TARGET PRG0_loc_CFC0"),
    (0xAE1D, "\
PRG0:AE1D  20 31 A7      jsr PRG0_loc_A731 => TARGET PRG0_loc_A731"),
    (0xAE20, "\
                    PRG0_loc_AE20:
PRG0:AE20  60            rts "),
    (0xAE21, "\
                    PRG0_loc_AE21:
PRG0:AE21  68            pul a
PRG0:AE22  60            rts "),
    (0xAE23, "\
                    PRG0_loc_AE23:
PRG0:AE23  98            mov a, y
PRG0:AE24  48            psh a
PRG0:AE25  0A            shl a
PRG0:AE26  0A            shl a
PRG0:AE27  0A            shl a
PRG0:AE28  0A            shl a
PRG0:AE29  38            set c
PRG0:AE2A  E9 0F         sbc a, 15
PRG0:AE2C  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:AE2E  18            clr c
PRG0:AE2F  69 1F         adc a, 0x1F
PRG0:AE31  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:AE33  8A            mov a, x
PRG0:AE34  48            psh a
PRG0:AE35  0A            shl a
PRG0:AE36  0A            shl a
PRG0:AE37  0A            shl a
PRG0:AE38  0A            shl a
PRG0:AE39  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:AE3B  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:AE3D  A9 00         li  a, 0
PRG0:AE3F  2A            rol a
PRG0:AE40  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:AE42  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:AE44  A5 A9         ld  a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:AE46  38            set c
PRG0:AE47  E9 0F         sbc a, 15
PRG0:AE49  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:AE4B  A5 AA         ld  a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:AE4D  E9 00         sbc a, 0
PRG0:AE4F  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:AE51  A5 AB         ld  a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:AE53  18            clr c
PRG0:AE54  69 10         adc a, 0x10
PRG0:AE56  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:AE58  A5 AC         ld  a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:AE5A  69 00         adc a, 0
PRG0:AE5C  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:AE5E  A2 00         li  x, 0"),
    (0xAE60, "\
                    PRG0_loc_AE60:
PRG0:AE60  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:AE63  F0 2B         beq PRG0_loc_AE90 => TARGET PRG0_loc_AE90"),
    (0xAE65, "\
PRG0:AE65  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:AE68  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:AE6A  90 24         bcc PRG0_loc_AE90 => TARGET PRG0_loc_AE90"),
    (0xAE6C, "\
PRG0:AE6C  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:AE6E  B0 20         bcs PRG0_loc_AE90 => TARGET PRG0_loc_AE90"),
    (0xAE70, "\
PRG0:AE70  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:AE73  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:AE75  90 19         bcc PRG0_loc_AE90 => TARGET PRG0_loc_AE90"),
    (0xAE77, "\
PRG0:AE77  D0 07         bne PRG0_loc_AE80 => TARGET PRG0_loc_AE80"),
    (0xAE79, "\
PRG0:AE79  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:AE7C  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:AE7E  90 10         bcc PRG0_loc_AE90 => TARGET PRG0_loc_AE90"),
    (0xAE80, "\
                    PRG0_loc_AE80:
PRG0:AE80  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:AE83  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:AE85  90 14         bcc PRG0_loc_AE9B => TARGET PRG0_loc_AE9B"),
    (0xAE87, "\
PRG0:AE87  D0 07         bne PRG0_loc_AE90 => TARGET PRG0_loc_AE90"),
    (0xAE89, "\
PRG0:AE89  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:AE8C  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:AE8E  90 0B         bcc PRG0_loc_AE9B => TARGET PRG0_loc_AE9B"),
    (0xAE90, "\
                    PRG0_loc_AE90:
PRG0:AE90  E8            inc x
PRG0:AE91  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:AE93  90 CB         bcc PRG0_loc_AE60 => TARGET PRG0_loc_AE60"),
    (0xAE95, "\
PRG0:AE95  68            pul a
PRG0:AE96  AA            mov x, a
PRG0:AE97  68            pul a
PRG0:AE98  A8            mov y, a
PRG0:AE99  18            clr c
PRG0:AE9A  60            rts "),
    (0xAE9B, "\
                    PRG0_loc_AE9B:
PRG0:AE9B  68            pul a
PRG0:AE9C  AA            mov x, a
PRG0:AE9D  68            pul a
PRG0:AE9E  A8            mov y, a
PRG0:AE9F  38            set c
PRG0:AEA0  60            rts "),
    (0xAEA1, "\
                    PRG0_loc_AEA1:
PRG0:AEA1  A2 00         li  x, 0"),
    (0xAEA3, "\
                    PRG0_loc_AEA3:
PRG0:AEA3  BD 00 06      ld  a, [RAM_loc_0600 + x]
PRG0:AEA6  D0 06         bne PRG0_loc_AEAE => TARGET PRG0_loc_AEAE"),
    (0xAEA8, "\
                    PRG0_loc_AEA8:
PRG0:AEA8  E8            inc x
PRG0:AEA9  E0 20         cmp x, 0x20
PRG0:AEAB  90 F6         bcc PRG0_loc_AEA3 => TARGET PRG0_loc_AEA3"),
    (0xAEAD, "\
PRG0:AEAD  60            rts "),
    (0xAEAE, "\
                    PRG0_loc_AEAE:
PRG0:AEAE  DE 00 06      dec [RAM_loc_0600 + x]
PRG0:AEB1  BD 00 06      ld  a, [RAM_loc_0600 + x]
PRG0:AEB4  C9 06         cmp a, 6
PRG0:AEB6  B0 F0         bcs PRG0_loc_AEA8 => TARGET PRG0_loc_AEA8"),
    (0xAEB8, "\
PRG0:AEB8  C9 05         cmp a, 5
PRG0:AEBA  F0 2A         beq PRG0_loc_AEE6 => TARGET PRG0_loc_AEE6"),
    (0xAEBC, "\
PRG0:AEBC  C9 02         cmp a, 2
PRG0:AEBE  F0 15         beq PRG0_loc_AED5 => TARGET PRG0_loc_AED5"),
    (0xAEC0, "\
PRG0:AEC0  C9 00         cmp a, 0
PRG0:AEC2  D0 E4         bne PRG0_loc_AEA8 => TARGET PRG0_loc_AEA8"),
    (0xAEC4, "\
PRG0:AEC4  8A            mov a, x
PRG0:AEC5  48            psh a
PRG0:AEC6  BC 40 06      ld  y, [RAM_loc_0640 + x]
PRG0:AEC9  BD 20 06      ld  a, [RAM_loc_0620 + x]
PRG0:AECC  AA            mov x, a
PRG0:AECD  20 65 AF      jsr PRG0_loc_AF65 => TARGET PRG0_loc_AF65"),
    (0xAED0, "\
PRG0:AED0  68            pul a
PRG0:AED1  AA            mov x, a
PRG0:AED2  4C A8 AE      jmp PRG0_loc_AEA8 => TARGET PRG0_loc_AEA8"),
    (0xAED5, "\
                    PRG0_loc_AED5:
PRG0:AED5  8A            mov a, x
PRG0:AED6  48            psh a
PRG0:AED7  BC 40 06      ld  y, [RAM_loc_0640 + x]
PRG0:AEDA  BD 20 06      ld  a, [RAM_loc_0620 + x]
PRG0:AEDD  AA            mov x, a
PRG0:AEDE  20 50 AF      jsr PRG0_loc_AF50 => TARGET PRG0_loc_AF50"),
    (0xAEE1, "\
PRG0:AEE1  68            pul a
PRG0:AEE2  AA            mov x, a
PRG0:AEE3  4C A8 AE      jmp PRG0_loc_AEA8 => TARGET PRG0_loc_AEA8"),
    (0xAEE6, "\
                    PRG0_loc_AEE6:
PRG0:AEE6  8A            mov a, x
PRG0:AEE7  48            psh a
PRG0:AEE8  BC 40 06      ld  y, [RAM_loc_0640 + x]
PRG0:AEEB  BD 20 06      ld  a, [RAM_loc_0620 + x]
PRG0:AEEE  AA            mov x, a
PRG0:AEEF  20 9C B2      jsr PRG0_loc_B29C => TARGET PRG0_loc_B29C"),
    (0xAEF2, "\
PRG0:AEF2  A9 05         li  a, 5
PRG0:AEF4  20 3D B2      jsr PRG0_loc_B23D => TARGET PRG0_loc_B23D"),
    (0xAEF7, "\
PRG0:AEF7  20 5F B2      jsr PRG0_loc_B25F => TARGET PRG0_loc_B25F"),
    (0xAEFA, "\
PRG0:AEFA  20 DB AF      jsr PRG0_loc_AFDB => TARGET PRG0_loc_AFDB"),
    (0xAEFD, "\
PRG0:AEFD  20 91 A6      jsr PRG0_loc_A691 => TARGET PRG0_loc_A691"),
    (0xAF00, "\
PRG0:AF00  68            pul a
PRG0:AF01  AA            mov x, a
PRG0:AF02  4C A8 AE      jmp PRG0_loc_AEA8 => TARGET PRG0_loc_AEA8"),
    (0xAF05, "\
                    PRG0_loc_AF05:
PRG0:AF05  48            psh a
PRG0:AF06  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]"),
    (0xAF08, "\
                    PRG0_loc_AF08:
PRG0:AF08  A2 00         li  x, 0"),
    (0xAF0A, "\
                    PRG0_loc_AF0A:
PRG0:AF0A  BD 00 06      ld  a, [RAM_loc_0600 + x]
PRG0:AF0D  F0 0B         beq PRG0_loc_AF1A => TARGET PRG0_loc_AF1A"),
    (0xAF0F, "\
PRG0:AF0F  E8            inc x
PRG0:AF10  E0 20         cmp x, 0x20
PRG0:AF12  90 F6         bcc PRG0_loc_AF0A => TARGET PRG0_loc_AF0A"),
    (0xAF14, "\
PRG0:AF14  20 A1 AE      jsr PRG0_loc_AEA1 => TARGET PRG0_loc_AEA1"),
    (0xAF17, "\
PRG0:AF17  4C 08 AF      jmp PRG0_loc_AF08 => TARGET PRG0_loc_AF08"),
    (0xAF1A, "\
                    PRG0_loc_AF1A:
PRG0:AF1A  68            pul a
PRG0:AF1B  9D 00 06      st  a, [RAM_loc_0600 + x]
PRG0:AF1E  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AF20  9D 20 06      st  a, [RAM_loc_0620 + x]
PRG0:AF23  98            mov a, y
PRG0:AF24  9D 40 06      st  a, [RAM_loc_0640 + x]
PRG0:AF27  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AF29  60            rts "),
    (0xAF2A, "\
                    PRG0_loc_AF2A:
PRG0:AF2A  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:AF2C  A2 00         li  x, 0"),
    (0xAF2E, "\
                    PRG0_loc_AF2E:
PRG0:AF2E  BD 00 06      ld  a, [RAM_loc_0600 + x]
PRG0:AF31  D0 08         bne PRG0_loc_AF3B => TARGET PRG0_loc_AF3B"),
    (0xAF33, "\
                    PRG0_loc_AF33:
PRG0:AF33  E8            inc x
PRG0:AF34  E0 20         cmp x, 0x20
PRG0:AF36  B0 15         bcs PRG0_loc_AF4D => TARGET PRG0_loc_AF4D"),
    (0xAF38, "\
PRG0:AF38  4C 2E AF      jmp PRG0_loc_AF2E => TARGET PRG0_loc_AF2E"),
    (0xAF3B, "\
                    PRG0_loc_AF3B:
PRG0:AF3B  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AF3D  DD 20 06      cmp a, [RAM_loc_0620 + x]
PRG0:AF40  D0 F1         bne PRG0_loc_AF33 => TARGET PRG0_loc_AF33"),
    (0xAF42, "\
PRG0:AF42  98            mov a, y
PRG0:AF43  DD 40 06      cmp a, [RAM_loc_0640 + x]
PRG0:AF46  D0 EB         bne PRG0_loc_AF33 => TARGET PRG0_loc_AF33"),
    (0xAF48, "\
PRG0:AF48  A9 00         li  a, 0
PRG0:AF4A  9D 00 06      st  a, [RAM_loc_0600 => WRITE RAM_loc_0600 + x]"),
    (0xAF4D, "\
                    PRG0_loc_AF4D:
PRG0:AF4D  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AF4F  60            rts "),
    (0xAF50, "\
                    PRG0_loc_AF50:
PRG0:AF50  88            dec y
PRG0:AF51  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF54, "\
PRG0:AF54  C8            inc y
PRG0:AF55  CA            dec x
PRG0:AF56  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF59, "\
PRG0:AF59  C8            inc y
PRG0:AF5A  E8            inc x
PRG0:AF5B  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF5E, "\
PRG0:AF5E  88            dec y
PRG0:AF5F  E8            inc x
PRG0:AF60  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF63, "\
PRG0:AF63  CA            dec x
PRG0:AF64  60            rts "),
    (0xAF65, "\
                    PRG0_loc_AF65:
PRG0:AF65  88            dec y
PRG0:AF66  CA            dec x
PRG0:AF67  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF6A, "\
PRG0:AF6A  C8            inc y
PRG0:AF6B  C8            inc y
PRG0:AF6C  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF6F, "\
PRG0:AF6F  E8            inc x
PRG0:AF70  E8            inc x
PRG0:AF71  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF74, "\
PRG0:AF74  88            dec y
PRG0:AF75  88            dec y
PRG0:AF76  20 7C AF      jsr PRG0_loc_AF7C => TARGET PRG0_loc_AF7C"),
    (0xAF79, "\
PRG0:AF79  C8            inc y
PRG0:AF7A  CA            dec x
PRG0:AF7B  60            rts "),
    (0xAF7C, "\
                    PRG0_loc_AF7C:
PRG0:AF7C  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xAF7F, "\
PRG0:AF7F  C9 3E         cmp a, 0x3E
PRG0:AF81  B0 15         bcs PRG0_loc_AF98 => TARGET PRG0_loc_AF98"),
    (0xAF83, "\
PRG0:AF83  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:AF85  48            psh a
PRG0:AF86  0A            shl a
PRG0:AF87  AA            mov x, a
PRG0:AF88  BD A5 85      ld  a, [PRG0_loc_85A5 + x]
PRG0:AF8B  85 04         st  a, [RAM_loc_0004 => WRITE RAM_loc_0004]
PRG0:AF8D  BD A6 85      ld  a, [PRG0_loc_85A6 + x]
PRG0:AF90  85 05         st  a, [RAM_loc_0005 => WRITE RAM_loc_0005]
PRG0:AF92  68            pul a
PRG0:AF93  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:AF95  6C 04 00      jmp [RAM_loc_0004 => READ RAM_loc_0004]"),
    (0xAF98, "\
                    PRG0_loc_AF98:
PRG0:AF98  60            rts "),
    (0xAF99, "\
PRG0:AF99 [66 unexplored byte(s)]
PRG0:AF99 20 2A AF A9 06 20 05 AF 4C DA AF 20 DD B1 20 9C
PRG0:AFA9 B2 A9 05 20 3D B2 4C D7 AF A9 1D 4C CD AF A9 21
PRG0:AFB9 4C CD AF A9 22 4C CD AF A9 24 4C CD AF A9 25 4C
PRG0:AFC9 CD AF A9 18 84 0C A0 00 91 0A A4 0C A9 01 20 5F
PRG0:AFD9 B2 60"),
    (0xAFDB, "\
                    PRG0_loc_AFDB:
PRG0:AFDB  98            mov a, y
PRG0:AFDC  48            psh a
PRG0:AFDD  0A            shl a
PRG0:AFDE  0A            shl a
PRG0:AFDF  0A            shl a
PRG0:AFE0  0A            shl a
PRG0:AFE1  38            set c
PRG0:AFE2  E9 1A         sbc a, 0x1A
PRG0:AFE4  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:AFE6  18            clr c
PRG0:AFE7  69 35         adc a, 0x35
PRG0:AFE9  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:AFEB  8A            mov a, x
PRG0:AFEC  48            psh a
PRG0:AFED  0A            shl a
PRG0:AFEE  0A            shl a
PRG0:AFEF  0A            shl a
PRG0:AFF0  0A            shl a
PRG0:AFF1  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:AFF3  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:AFF5  A9 00         li  a, 0
PRG0:AFF7  2A            rol a
PRG0:AFF8  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:AFFA  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:AFFC  A5 A9         ld  a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:AFFE  38            set c
PRG0:AFFF  E9 1A         sbc a, 0x1A
PRG0:B001  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:B003  A5 AA         ld  a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:B005  E9 00         sbc a, 0
PRG0:B007  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:B009  B0 06         bcs PRG0_loc_B011 => TARGET PRG0_loc_B011"),
    (0xB00B, "\
PRG0:B00B  A9 00         li  a, 0
PRG0:B00D  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:B00F  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]"),
    (0xB011, "\
                    PRG0_loc_B011:
PRG0:B011  A5 AB         ld  a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:B013  18            clr c
PRG0:B014  69 1B         adc a, 0x1B
PRG0:B016  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:B018  A5 AC         ld  a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:B01A  69 00         adc a, 0
PRG0:B01C  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:B01E  A5 4B         ld  a, [RAM_loc_004B => READ RAM_loc_004B]
PRG0:B020  D0 2B         bne PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB022, "\
PRG0:B022  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:B024  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:B026  90 25         bcc PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB028, "\
PRG0:B028  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:B02A  B0 21         bcs PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB02C, "\
PRG0:B02C  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B02E  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:B030  90 1B         bcc PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB032, "\
PRG0:B032  D0 06         bne PRG0_loc_B03A => TARGET PRG0_loc_B03A"),
    (0xB034, "\
PRG0:B034  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B036  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:B038  90 13         bcc PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB03A, "\
                    PRG0_loc_B03A:
PRG0:B03A  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B03C  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:B03E  90 08         bcc PRG0_loc_B048 => TARGET PRG0_loc_B048"),
    (0xB040, "\
PRG0:B040  D0 0B         bne PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB042, "\
PRG0:B042  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B044  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:B046  B0 05         bcs PRG0_loc_B04D => TARGET PRG0_loc_B04D"),
    (0xB048, "\
                    PRG0_loc_B048:
PRG0:B048  A9 00         li  a, 0
PRG0:B04A  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xB04D, "\
                    PRG0_loc_B04D:
PRG0:B04D  A2 00         li  x, 0"),
    (0xB04F, "\
                    PRG0_loc_B04F:
PRG0:B04F  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B052  D0 08         bne PRG0_loc_B05C => TARGET PRG0_loc_B05C"),
    (0xB054, "\
                    PRG0_loc_B054:
PRG0:B054  E8            inc x
PRG0:B055  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:B057  90 F6         bcc PRG0_loc_B04F => TARGET PRG0_loc_B04F"),
    (0xB059, "\
PRG0:B059  4C AA B0      jmp PRG0_loc_B0AA => TARGET PRG0_loc_B0AA"),
    (0xB05C, "\
                    PRG0_loc_B05C:
PRG0:B05C  C9 18         cmp a, 0x18
PRG0:B05E  90 F4         bcc PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB060, "\
PRG0:B060  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:B063  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:B065  90 ED         bcc PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB067, "\
PRG0:B067  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:B069  B0 E9         bcs PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB06B, "\
PRG0:B06B  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B06E  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:B070  90 E2         bcc PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB072, "\
PRG0:B072  D0 07         bne PRG0_loc_B07B => TARGET PRG0_loc_B07B"),
    (0xB074, "\
PRG0:B074  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B077  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:B079  90 D9         bcc PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB07B, "\
                    PRG0_loc_B07B:
PRG0:B07B  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B07E  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:B080  90 09         bcc PRG0_loc_B08B => TARGET PRG0_loc_B08B"),
    (0xB082, "\
PRG0:B082  D0 D0         bne PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB084, "\
PRG0:B084  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B087  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:B089  B0 C9         bcs PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB08B, "\
                    PRG0_loc_B08B:
PRG0:B08B  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B08E  C9 27         cmp a, 0x27
PRG0:B090  B0 C2         bcs PRG0_loc_B054 => TARGET PRG0_loc_B054"),
    (0xB092, "\
PRG0:B092  38            set c
PRG0:B093  E9 18         sbc a, 0x18
PRG0:B095  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:B097  48            psh a
PRG0:B098  0A            shl a
PRG0:B099  AA            mov x, a
PRG0:B09A  BD 21 86      ld  a, [PRG0_loc_8621 + x]
PRG0:B09D  85 04         st  a, [RAM_loc_0004 => WRITE RAM_loc_0004]
PRG0:B09F  BD 22 86      ld  a, [PRG0_loc_8622 + x]
PRG0:B0A2  85 05         st  a, [RAM_loc_0005 => WRITE RAM_loc_0005]
PRG0:B0A4  68            pul a
PRG0:B0A5  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B0A7  6C 04 00      jmp [RAM_loc_0004 => READ RAM_loc_0004]"),
    (0xB0AA, "\
                    PRG0_loc_B0AA:
PRG0:B0AA  A2 00         li  x, 0"),
    (0xB0AC, "\
                    PRG0_loc_B0AC:
PRG0:B0AC  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B0AF  D0 0A         bne PRG0_loc_B0BB => TARGET PRG0_loc_B0BB"),
    (0xB0B1, "\
                    PRG0_loc_B0B1:
PRG0:B0B1  E8            inc x
PRG0:B0B2  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:B0B4  90 F6         bcc PRG0_loc_B0AC => TARGET PRG0_loc_B0AC"),
    (0xB0B6, "\
PRG0:B0B6  68            pul a
PRG0:B0B7  AA            mov x, a
PRG0:B0B8  68            pul a
PRG0:B0B9  A8            mov y, a
PRG0:B0BA  60            rts "),
    (0xB0BB, "\
                    PRG0_loc_B0BB:
PRG0:B0BB  C9 51         cmp a, 0x51
PRG0:B0BD  90 F2         bcc PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0BF, "\
PRG0:B0BF  C9 A8         cmp a, 0xA8
PRG0:B0C1  F0 EE         beq PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0C3, "\
PRG0:B0C3  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:B0C6  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:B0C8  90 E7         bcc PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0CA, "\
PRG0:B0CA  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:B0CC  B0 E3         bcs PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0CE, "\
PRG0:B0CE  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:B0D1  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:B0D3  90 DC         bcc PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0D5, "\
PRG0:B0D5  D0 07         bne PRG0_loc_B0DE => TARGET PRG0_loc_B0DE"),
    (0xB0D7, "\
PRG0:B0D7  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:B0DA  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:B0DC  90 D3         bcc PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0DE, "\
                    PRG0_loc_B0DE:
PRG0:B0DE  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:B0E1  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:B0E3  90 09         bcc PRG0_loc_B0EE => TARGET PRG0_loc_B0EE"),
    (0xB0E5, "\
PRG0:B0E5  D0 CA         bne PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0E7, "\
PRG0:B0E7  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:B0EA  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:B0EC  B0 C3         bcs PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB0EE, "\
                    PRG0_loc_B0EE:
PRG0:B0EE  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B0F1  C9 87         cmp a, 0x87
PRG0:B0F3  B0 12         bcs PRG0_loc_B107 => TARGET PRG0_loc_B107"),
    (0xB0F5, "\
PRG0:B0F5  C9 75         cmp a, 0x75
PRG0:B0F7  B0 07         bcs PRG0_loc_B100 => TARGET PRG0_loc_B100"),
    (0xB0F9, "\
PRG0:B0F9  C9 6C         cmp a, 0x6C
PRG0:B0FB  B0 1C         bcs PRG0_loc_B119 => TARGET PRG0_loc_B119"),
    (0xB0FD, "\
PRG0:B0FD  4C 26 B1      jmp PRG0_loc_B126 => TARGET PRG0_loc_B126"),
    (0xB100, "\
                    PRG0_loc_B100:
PRG0:B100  C9 7E         cmp a, 0x7E
PRG0:B102  B0 1F         bcs PRG0_loc_B123 => TARGET PRG0_loc_B123"),
    (0xB104, "\
PRG0:B104  4C 26 B1      jmp PRG0_loc_B126 => TARGET PRG0_loc_B126"),
    (0xB107, "\
                    PRG0_loc_B107:
PRG0:B107  C9 99         cmp a, 0x99
PRG0:B109  B0 1B         bcs PRG0_loc_B126 => TARGET PRG0_loc_B126"),
    (0xB10B, "\
PRG0:B10B  C9 90         cmp a, 0x90
PRG0:B10D  B0 05         bcs PRG0_loc_B114 => TARGET PRG0_loc_B114"),
    (0xB10F, "\
PRG0:B10F  A9 90         li  a, 0x90
PRG0:B111  4C 1B B1      jmp PRG0_loc_B11B => TARGET PRG0_loc_B11B"),
    (0xB114, "\
                    PRG0_loc_B114:
PRG0:B114  A9 99         li  a, 0x99
PRG0:B116  4C 1B B1      jmp PRG0_loc_B11B => TARGET PRG0_loc_B11B"),
    (0xB119, "\
                    PRG0_loc_B119:
PRG0:B119  A9 75         li  a, 0x75"),
    (0xB11B, "\
                    PRG0_loc_B11B:
PRG0:B11B  9D 80 07      st  a, [RAM_loc_0780 => WRITE RAM_loc_0780 + x]
PRG0:B11E  A9 1E         li  a, 0x1E
PRG0:B120  9D E0 07      st  a, [RAM_loc_07E0 => WRITE RAM_loc_07E0 + x]"),
    (0xB123, "\
                    PRG0_loc_B123:
PRG0:B123  4C B1 B0      jmp PRG0_loc_B0B1 => TARGET PRG0_loc_B0B1"),
    (0xB126, "\
                    PRG0_loc_B126:
PRG0:B126  A9 01         li  a, 1
PRG0:B128  20 70 B9      jsr PRG0_loc_B970 => TARGET PRG0_loc_B970"),
    (0xB12B, "\
PRG0:B12B  20 B9 A6      jsr PRG0_loc_A6B9 => TARGET PRG0_loc_A6B9"),
    (0xB12E, "\
PRG0:B12E  4C 23 B1      jmp PRG0_loc_B123 => TARGET PRG0_loc_B123"),
    (0xB131, "\
PRG0:B131 [210 unexplored byte(s)]
PRG0:B131 8A 48 BD CC 06 48 BC B1 06 BD 96 06 48 BD 7B 06
PRG0:B141 AA 68 20 2B CA A6 08 A4 09 68 C9 06 F0 16 90 0A
PRG0:B151 A5 06 C9 09 90 15 E8 4C 6C B1 A5 06 C9 08 90 0B
PRG0:B161 E8 4C 6C B1 A5 07 C9 08 90 01 C8 A9 06 20 05 AF
PRG0:B171 68 AA A9 05 9D CC 06 A8 B9 66 84 9D 60 06 B9 67
PRG0:B181 84 9D E7 06 4C A1 B1 A9 21 4C 9E B1 A9 22 4C 9E
PRG0:B191 B1 A9 24 4C 9E B1 A9 25 4C 9E B1 A9 1D 9D 60 06
PRG0:B1A1 4C 54 B0 48 86 0C C9 0F D0 0A A6 29 B5 C4 F0 04
          ..."),
    (0xB203, "\
                    PRG0_loc_B203:
PRG0:B203  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:B205  A2 00         li  x, 0"),
    (0xB207, "\
                    PRG0_loc_B207:
PRG0:B207  BD A0 04      ld  a, [RAM_loc_04A0 + x]
PRG0:B20A  D0 1E         bne PRG0_loc_B22A => TARGET PRG0_loc_B22A"),
    (0xB20C, "\
                    PRG0_loc_B20C:
PRG0:B20C  E8            inc x
PRG0:B20D  E0 20         cmp x, 0x20
PRG0:B20F  90 F6         bcc PRG0_loc_B207 => TARGET PRG0_loc_B207"),
    (0xB211, "\
PRG0:B211  A5 5B         ld  a, [RAM_loc_005B => READ RAM_loc_005B]
PRG0:B213  F0 10         beq PRG0_loc_B225 => TARGET PRG0_loc_B225"),
    (0xB215, "\
PRG0:B215  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B217  C5 59         cmp a, [RAM_loc_0059 => READ RAM_loc_0059]
PRG0:B219  D0 0A         bne PRG0_loc_B225 => TARGET PRG0_loc_B225"),
    (0xB21B, "\
PRG0:B21B  98            mov a, y
PRG0:B21C  C5 5A         cmp a, [RAM_loc_005A => READ RAM_loc_005A]
PRG0:B21E  D0 05         bne PRG0_loc_B225 => TARGET PRG0_loc_B225"),
    (0xB220, "\
PRG0:B220  A9 01         li  a, 1
PRG0:B222  4C 27 B2      jmp PRG0_loc_B227 => TARGET PRG0_loc_B227"),
    (0xB225, "\
                    PRG0_loc_B225:
PRG0:B225  A9 00         li  a, 0"),
    (0xB227, "\
                    PRG0_loc_B227:
PRG0:B227  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B229  60            rts "),
    (0xB22A, "\
                    PRG0_loc_B22A:
PRG0:B22A  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B22C  DD C0 04      cmp a, [RAM_loc_04C0 + x]
PRG0:B22F  D0 DB         bne PRG0_loc_B20C => TARGET PRG0_loc_B20C"),
    (0xB231, "\
PRG0:B231  98            mov a, y
PRG0:B232  DD E0 04      cmp a, [RAM_loc_04E0 + x]
PRG0:B235  D0 D5         bne PRG0_loc_B20C => TARGET PRG0_loc_B20C"),
    (0xB237, "\
PRG0:B237  BD A0 04      ld  a, [RAM_loc_04A0 + x]
PRG0:B23A  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B23C  60            rts "),
    (0xB23D, "\
                    PRG0_loc_B23D:
PRG0:B23D  C9 05         cmp a, 5
PRG0:B23F  D0 0C         bne PRG0_loc_B24D => TARGET PRG0_loc_B24D"),
    (0xB241, "\
PRG0:B241  20 03 B2      jsr PRG0_loc_B203 => TARGET PRG0_loc_B203"),
    (0xB244, "\
PRG0:B244  C9 00         cmp a, 0
PRG0:B246  F0 03         beq PRG0_loc_B24B => TARGET PRG0_loc_B24B"),
    (0xB248, "\
PRG0:B248  A9 99         li  a, 0x99
PRG0:B24A  60            rts "),
    (0xB24B, "\
                    PRG0_loc_B24B:
PRG0:B24B  A9 05         li  a, 5"),
    (0xB24D, "\
                    PRG0_loc_B24D:
PRG0:B24D  60            rts "),
    (0xB24E, "\
PRG0:B24E [17 unexplored byte(s)]
PRG0:B24E C9 91 D0 0C 20 03 B2 C9 00 F0 03 A9 9F 60 A9 91
PRG0:B25E 60"),
    (0xB25F, "\
                    PRG0_loc_B25F:
PRG0:B25F  48            psh a
PRG0:B260  98            mov a, y
PRG0:B261  48            psh a
PRG0:B262  8A            mov a, x
PRG0:B263  48            psh a"),
    (0xB264, "\
                    PRG0_loc_B264:
PRG0:B264  A2 00         li  x, 0"),
    (0xB266, "\
                    PRG0_loc_B266:
PRG0:B266  BD 80 05      ld  a, [RAM_loc_0580 + x]
PRG0:B269  F0 0B         beq PRG0_loc_B276 => TARGET PRG0_loc_B276"),
    (0xB26B, "\
PRG0:B26B  E8            inc x
PRG0:B26C  E0 20         cmp x, 0x20
PRG0:B26E  90 F6         bcc PRG0_loc_B266 => TARGET PRG0_loc_B266"),
    (0xB270, "\
PRG0:B270  20 C4 B2      jsr PRG0_loc_B2C4 => TARGET PRG0_loc_B2C4"),
    (0xB273, "\
PRG0:B273  4C 64 B2      jmp PRG0_loc_B264 => TARGET PRG0_loc_B264"),
    (0xB276, "\
                    PRG0_loc_B276:
PRG0:B276  68            pul a
PRG0:B277  9D A0 05      st  a, [RAM_loc_05A0 + x]
PRG0:B27A  68            pul a
PRG0:B27B  9D C0 05      st  a, [RAM_loc_05C0 + x]
PRG0:B27E  68            pul a
PRG0:B27F  9D 80 05      st  a, [RAM_loc_0580 + x]
PRG0:B282  A8            mov y, a
PRG0:B283  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:B286  9D E0 05      st  a, [RAM_loc_05E0 + x]
PRG0:B289  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:B28C  48            psh a
PRG0:B28D  BC C0 05      ld  y, [RAM_loc_05C0 + x]
PRG0:B290  BD A0 05      ld  a, [RAM_loc_05A0 + x]
PRG0:B293  AA            mov x, a
PRG0:B294  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xB297, "\
PRG0:B297  68            pul a
PRG0:B298  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xB29B, "\
PRG0:B29B  60            rts "),
    (0xB29C, "\
                    PRG0_loc_B29C:
PRG0:B29C  48            psh a
PRG0:B29D  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:B29F  A2 00         li  x, 0"),
    (0xB2A1, "\
                    PRG0_loc_B2A1:
PRG0:B2A1  BD 80 05      ld  a, [RAM_loc_0580 + x]
PRG0:B2A4  D0 08         bne PRG0_loc_B2AE => TARGET PRG0_loc_B2AE"),
    (0xB2A6, "\
                    PRG0_loc_B2A6:
PRG0:B2A6  E8            inc x
PRG0:B2A7  E0 20         cmp x, 0x20
PRG0:B2A9  B0 15         bcs PRG0_loc_B2C0 => TARGET PRG0_loc_B2C0"),
    (0xB2AB, "\
PRG0:B2AB  4C A1 B2      jmp PRG0_loc_B2A1 => TARGET PRG0_loc_B2A1"),
    (0xB2AE, "\
                    PRG0_loc_B2AE:
PRG0:B2AE  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B2B0  DD A0 05      cmp a, [RAM_loc_05A0 + x]
PRG0:B2B3  D0 F1         bne PRG0_loc_B2A6 => TARGET PRG0_loc_B2A6"),
    (0xB2B5, "\
PRG0:B2B5  98            mov a, y
PRG0:B2B6  DD C0 05      cmp a, [RAM_loc_05C0 + x]
PRG0:B2B9  D0 EB         bne PRG0_loc_B2A6 => TARGET PRG0_loc_B2A6"),
    (0xB2BB, "\
PRG0:B2BB  A9 00         li  a, 0
PRG0:B2BD  9D 80 05      st  a, [RAM_loc_0580 => WRITE RAM_loc_0580 + x]"),
    (0xB2C0, "\
                    PRG0_loc_B2C0:
PRG0:B2C0  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B2C2  68            pul a
PRG0:B2C3  60            rts "),
    (0xB2C4, "\
                    PRG0_loc_B2C4:
PRG0:B2C4  A2 00         li  x, 0"),
    (0xB2C6, "\
                    PRG0_loc_B2C6:
PRG0:B2C6  BD 80 05      ld  a, [RAM_loc_0580 + x]
PRG0:B2C9  F0 32         beq PRG0_loc_B2FD => TARGET PRG0_loc_B2FD"),
    (0xB2CB, "\
PRG0:B2CB  DE E0 05      dec [RAM_loc_05E0 + x]
PRG0:B2CE  D0 2D         bne PRG0_loc_B2FD => TARGET PRG0_loc_B2FD"),
    (0xB2D0, "\
PRG0:B2D0  18            clr c
PRG0:B2D1  69 02         adc a, 2
PRG0:B2D3  9D 80 05      st  a, [RAM_loc_0580 + x]
PRG0:B2D6  A8            mov y, a
PRG0:B2D7  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:B2DA  D0 06         bne PRG0_loc_B2E2 => TARGET PRG0_loc_B2E2"),
    (0xB2DC, "\
PRG0:B2DC  9D 80 05      st  a, [RAM_loc_0580 + x]
PRG0:B2DF  4C E5 B2      jmp PRG0_loc_B2E5 => TARGET PRG0_loc_B2E5"),
    (0xB2E2, "\
                    PRG0_loc_B2E2:
PRG0:B2E2  9D E0 05      st  a, [RAM_loc_05E0 + x]"),
    (0xB2E5, "\
                    PRG0_loc_B2E5:
PRG0:B2E5  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:B2E8  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:B2EA  BC C0 05      ld  y, [RAM_loc_05C0 + x]
PRG0:B2ED  8A            mov a, x
PRG0:B2EE  48            psh a
PRG0:B2EF  BD A0 05      ld  a, [RAM_loc_05A0 + x]
PRG0:B2F2  AA            mov x, a
PRG0:B2F3  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xB2F6, "\
PRG0:B2F6  A5 0D         ld  a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:B2F8  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xB2FB, "\
PRG0:B2FB  68            pul a
PRG0:B2FC  AA            mov x, a"),
    (0xB2FD, "\
                    PRG0_loc_B2FD:
PRG0:B2FD  E8            inc x
PRG0:B2FE  E0 20         cmp x, 0x20
PRG0:B300  90 C4         bcc PRG0_loc_B2C6 => TARGET PRG0_loc_B2C6"),
    (0xB302, "\
PRG0:B302  60            rts "),
    (0xB303, "\
                    PRG0_loc_B303:
PRG0:B303  A2 00         li  x, 0"),
    (0xB305, "\
                    PRG0_loc_B305:
PRG0:B305  8A            mov a, x
PRG0:B306  48            psh a
PRG0:B307  0A            shl a
PRG0:B308  18            clr c
PRG0:B309  69 02         adc a, 2
PRG0:B30B  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:B30D  0A            shl a
PRG0:B30E  0A            shl a
PRG0:B30F  D0 04         bne PRG0_loc_B315 => TARGET PRG0_loc_B315"),
    (0xB311, "\
PRG0:B311  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:B313  0A            shl a
PRG0:B314  0A            shl a"),
    (0xB315, "\
                    PRG0_loc_B315:
PRG0:B315  A8            mov y, a
PRG0:B316  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B319  F0 4E         beq PRG0_loc_B369 => TARGET PRG0_loc_B369"),
    (0xB31B, "\
PRG0:B31B  AA            mov x, a
PRG0:B31C  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:B31F  99 01 02      st  a, [RAM_loc_0201 + y]
PRG0:B322  BD 5A 87      ld  a, [PRG0_loc_875A + x]
PRG0:B325  99 05 02      st  a, [RAM_loc_0205 + y]
PRG0:B328  BD D6 87      ld  a, [PRG0_loc_87D6 + x]
PRG0:B32B  99 02 02      st  a, [RAM_loc_0202 + y]
PRG0:B32E  99 06 02      st  a, [RAM_loc_0206 + y]
PRG0:B331  68            pul a
PRG0:B332  AA            mov x, a
PRG0:B333  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:B335  29 01         and a, 1
PRG0:B337  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B339  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B33C  38            set c
PRG0:B33D  E5 10         sbc a, [RAM_loc_0010 => READ RAM_loc_0010]
PRG0:B33F  48            psh a
PRG0:B340  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B343  E5 06         sbc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B345  90 2E         bcc PRG0_loc_B375 => TARGET PRG0_loc_B375"),
    (0xB347, "\
PRG0:B347  D0 20         bne PRG0_loc_B369 => TARGET PRG0_loc_B369"),
    (0xB349, "\
PRG0:B349  68            pul a
PRG0:B34A  99 03 02      st  a, [RAM_loc_0203 + y]
PRG0:B34D  C9 F8         cmp a, 0xF8
PRG0:B34F  B0 48         bcs PRG0_loc_B399 => TARGET PRG0_loc_B399"),
    (0xB351, "\
PRG0:B351  18            clr c
PRG0:B352  69 08         adc a, 8
PRG0:B354  99 07 02      st  a, [RAM_loc_0207 + y]
PRG0:B357  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:B35A  38            set c
PRG0:B35B  E9 01         sbc a, 1
PRG0:B35D  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B360  99 04 02      st  a, [RAM_loc_0204 + y]"),
    (0xB363, "\
                    PRG0_loc_B363:
PRG0:B363  E8            inc x
PRG0:B364  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:B366  90 9D         bcc PRG0_loc_B305 => TARGET PRG0_loc_B305"),
    (0xB368, "\
PRG0:B368  60            rts "),
    (0xB369, "\
                    PRG0_loc_B369:
PRG0:B369  68            pul a
PRG0:B36A  A9 F8         li  a, 0xF8
PRG0:B36C  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B36F  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B372  4C 63 B3      jmp PRG0_loc_B363 => TARGET PRG0_loc_B363"),
    (0xB375, "\
                    PRG0_loc_B375:
PRG0:B375  A9 F8         li  a, 0xF8
PRG0:B377  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B37A  68            pul a
PRG0:B37B  C9 F8         cmp a, 0xF8
PRG0:B37D  B0 08         bcs PRG0_loc_B387 => TARGET PRG0_loc_B387"),
    (0xB37F, "\
PRG0:B37F  A9 F8         li  a, 0xF8
PRG0:B381  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B384  4C 63 B3      jmp PRG0_loc_B363 => TARGET PRG0_loc_B363"),
    (0xB387, "\
                    PRG0_loc_B387:
PRG0:B387  18            clr c
PRG0:B388  69 08         adc a, 8
PRG0:B38A  99 07 02      st  a, [RAM_loc_0207 + y]
PRG0:B38D  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:B390  38            set c
PRG0:B391  E9 01         sbc a, 1
PRG0:B393  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B396  4C 63 B3      jmp PRG0_loc_B363 => TARGET PRG0_loc_B363"),
    (0xB399, "\
                    PRG0_loc_B399:
PRG0:B399  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:B39C  38            set c
PRG0:B39D  E9 01         sbc a, 1
PRG0:B39F  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B3A2  A9 F8         li  a, 0xF8
PRG0:B3A4  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B3A7  4C 63 B3      jmp PRG0_loc_B363 => TARGET PRG0_loc_B363"),
    (0xB3AA, "\
                    PRG0_loc_B3AA:
PRG0:B3AA  8A            mov a, x
PRG0:B3AB  48            psh a
PRG0:B3AC  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:B3AF  18            clr c
PRG0:B3B0  69 0B         adc a, 11
PRG0:B3B2  85 CB         st  a, [RAM_loc_00CB => WRITE RAM_loc_00CB]
PRG0:B3B4  38            set c
PRG0:B3B5  E9 17         sbc a, 0x17
PRG0:B3B7  85 CA         st  a, [RAM_loc_00CA => WRITE RAM_loc_00CA]
PRG0:B3B9  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B3BC  18            clr c
PRG0:B3BD  69 0F         adc a, 15
PRG0:B3BF  85 CE         st  a, [RAM_loc_00CE => WRITE RAM_loc_00CE]
PRG0:B3C1  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B3C4  69 00         adc a, 0
PRG0:B3C6  85 CF         st  a, [RAM_loc_00CF => WRITE RAM_loc_00CF]
PRG0:B3C8  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B3CB  38            set c
PRG0:B3CC  E9 10         sbc a, 0x10
PRG0:B3CE  85 CC         st  a, [RAM_loc_00CC => WRITE RAM_loc_00CC]
PRG0:B3D0  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B3D3  E9 00         sbc a, 0
PRG0:B3D5  85 CD         st  a, [RAM_loc_00CD => WRITE RAM_loc_00CD]
PRG0:B3D7  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B3DA  18            clr c
PRG0:B3DB  69 0B         adc a, 11
PRG0:B3DD  85 D2         st  a, [RAM_loc_00D2 => WRITE RAM_loc_00D2]
PRG0:B3DF  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B3E2  69 00         adc a, 0
PRG0:B3E4  85 D3         st  a, [RAM_loc_00D3 => WRITE RAM_loc_00D3]
PRG0:B3E6  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B3E9  38            set c
PRG0:B3EA  E9 0C         sbc a, 12
PRG0:B3EC  85 D0         st  a, [RAM_loc_00D0 => WRITE RAM_loc_00D0]
PRG0:B3EE  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B3F1  E9 00         sbc a, 0
PRG0:B3F3  85 D1         st  a, [RAM_loc_00D1 => WRITE RAM_loc_00D1]
PRG0:B3F5  A5 CB         ld  a, [RAM_loc_00CB => READ RAM_loc_00CB]
PRG0:B3F7  C5 54         cmp a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:B3F9  90 7C         bcc PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB3FB, "\
PRG0:B3FB  A5 CA         ld  a, [RAM_loc_00CA => READ RAM_loc_00CA]
PRG0:B3FD  C5 54         cmp a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:B3FF  B0 76         bcs PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB401, "\
PRG0:B401  A5 CF         ld  a, [RAM_loc_00CF => READ RAM_loc_00CF]
PRG0:B403  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B405  90 70         bcc PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB407, "\
PRG0:B407  D0 06         bne PRG0_loc_B40F => TARGET PRG0_loc_B40F"),
    (0xB409, "\
PRG0:B409  A5 CE         ld  a, [RAM_loc_00CE => READ RAM_loc_00CE]
PRG0:B40B  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B40D  90 68         bcc PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB40F, "\
                    PRG0_loc_B40F:
PRG0:B40F  A5 CD         ld  a, [RAM_loc_00CD => READ RAM_loc_00CD]
PRG0:B411  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B413  90 08         bcc PRG0_loc_B41D => TARGET PRG0_loc_B41D"),
    (0xB415, "\
PRG0:B415  D0 60         bne PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB417, "\
PRG0:B417  A5 CC         ld  a, [RAM_loc_00CC => READ RAM_loc_00CC]
PRG0:B419  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B41B  B0 5A         bcs PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB41D, "\
                    PRG0_loc_B41D:
PRG0:B41D  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B420  C9 18         cmp a, 0x18
PRG0:B422  D0 18         bne PRG0_loc_B43C => TARGET PRG0_loc_B43C"),
    (0xB424, "\
PRG0:B424  A9 91         li  a, 0x91
PRG0:B426  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:B429  A8            mov y, a
PRG0:B42A  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:B42D  9D 60 06      st  a, [RAM_loc_0660 + x]
PRG0:B430  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:B433  9D E7 06      st  a, [RAM_loc_06E7 + x]
PRG0:B436  20 C2 C6      jsr PRG0_loc_C6C2 => TARGET PRG0_loc_C6C2"),
    (0xB439, "\
PRG0:B439  4C 83 B4      jmp PRG0_loc_B483 => TARGET PRG0_loc_B483"),
    (0xB43C, "\
                    PRG0_loc_B43C:
PRG0:B43C  A5 93         ld  a, [RAM_loc_0093 => READ RAM_loc_0093]
PRG0:B43E  C9 09         cmp a, 9
PRG0:B440  F0 28         beq PRG0_loc_B46A => TARGET PRG0_loc_B46A"),
    (0xB442, "\
PRG0:B442  C9 00         cmp a, 0
PRG0:B444  F0 2C         beq PRG0_loc_B472 => TARGET PRG0_loc_B472"),
    (0xB446, "\
                    PRG0_loc_B446:
PRG0:B446  A5 D3         ld  a, [RAM_loc_00D3 => READ RAM_loc_00D3]
PRG0:B448  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B44A  90 2B         bcc PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB44C, "\
PRG0:B44C  D0 06         bne PRG0_loc_B454 => TARGET PRG0_loc_B454"),
    (0xB44E, "\
PRG0:B44E  A5 D2         ld  a, [RAM_loc_00D2 => READ RAM_loc_00D2]
PRG0:B450  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B452  90 23         bcc PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB454, "\
                    PRG0_loc_B454:
PRG0:B454  A5 D1         ld  a, [RAM_loc_00D1 => READ RAM_loc_00D1]
PRG0:B456  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B458  90 08         bcc PRG0_loc_B462 => TARGET PRG0_loc_B462"),
    (0xB45A, "\
PRG0:B45A  D0 1B         bne PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB45C, "\
PRG0:B45C  A5 D0         ld  a, [RAM_loc_00D0 => READ RAM_loc_00D0]
PRG0:B45E  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B460  B0 15         bcs PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB462, "\
                    PRG0_loc_B462:
PRG0:B462  A9 00         li  a, 0
PRG0:B464  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xB467, "\
PRG0:B467  4C 77 B4      jmp PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB46A, "\
                    PRG0_loc_B46A:
PRG0:B46A  20 20 C6      jsr PRG0_loc_C620 => TARGET PRG0_loc_C620"),
    (0xB46D, "\
PRG0:B46D  B0 D7         bcs PRG0_loc_B446 => TARGET PRG0_loc_B446"),
    (0xB46F, "\
PRG0:B46F  4C 77 B4      jmp PRG0_loc_B477 => TARGET PRG0_loc_B477"),
    (0xB472, "\
                    PRG0_loc_B472:
PRG0:B472  20 70 C6      jsr PRG0_loc_C670 => TARGET PRG0_loc_C670"),
    (0xB475, "\
PRG0:B475  B0 CF         bcs PRG0_loc_B446 => TARGET PRG0_loc_B446"),
    (0xB477, "\
                    PRG0_loc_B477:
PRG0:B477  A2 00         li  x, 0"),
    (0xB479, "\
                    PRG0_loc_B479:
PRG0:B479  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B47C  D0 08         bne PRG0_loc_B486 => TARGET PRG0_loc_B486"),
    (0xB47E, "\
                    PRG0_loc_B47E:
PRG0:B47E  E8            inc x
PRG0:B47F  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:B481  90 F6         bcc PRG0_loc_B479 => TARGET PRG0_loc_B479"),
    (0xB483, "\
                    PRG0_loc_B483:
PRG0:B483  68            pul a
PRG0:B484  AA            mov x, a
PRG0:B485  60            rts "),
    (0xB486, "\
                    PRG0_loc_B486:
PRG0:B486  C9 18         cmp a, 0x18
PRG0:B488  90 F4         bcc PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB48A, "\
PRG0:B48A  C9 A8         cmp a, 0xA8
PRG0:B48C  B0 F0         bcs PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB48E, "\
PRG0:B48E  A5 CB         ld  a, [RAM_loc_00CB => READ RAM_loc_00CB]
PRG0:B490  DD B0 07      cmp a, [RAM_loc_07B0 + x]
PRG0:B493  90 E9         bcc PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB495, "\
PRG0:B495  A5 CA         ld  a, [RAM_loc_00CA => READ RAM_loc_00CA]
PRG0:B497  DD B0 07      cmp a, [RAM_loc_07B0 + x]
PRG0:B49A  B0 E2         bcs PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB49C, "\
PRG0:B49C  A5 CF         ld  a, [RAM_loc_00CF => READ RAM_loc_00CF]
PRG0:B49E  DD A0 07      cmp a, [RAM_loc_07A0 + x]
PRG0:B4A1  90 DB         bcc PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4A3, "\
PRG0:B4A3  D0 07         bne PRG0_loc_B4AC => TARGET PRG0_loc_B4AC"),
    (0xB4A5, "\
PRG0:B4A5  A5 CE         ld  a, [RAM_loc_00CE => READ RAM_loc_00CE]
PRG0:B4A7  DD 90 07      cmp a, [RAM_loc_0790 + x]
PRG0:B4AA  90 D2         bcc PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4AC, "\
                    PRG0_loc_B4AC:
PRG0:B4AC  A5 CD         ld  a, [RAM_loc_00CD => READ RAM_loc_00CD]
PRG0:B4AE  DD A0 07      cmp a, [RAM_loc_07A0 + x]
PRG0:B4B1  90 09         bcc PRG0_loc_B4BC => TARGET PRG0_loc_B4BC"),
    (0xB4B3, "\
PRG0:B4B3  D0 C9         bne PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4B5, "\
PRG0:B4B5  A5 CC         ld  a, [RAM_loc_00CC => READ RAM_loc_00CC]
PRG0:B4B7  DD 90 07      cmp a, [RAM_loc_0790 + x]
PRG0:B4BA  B0 C2         bcs PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4BC, "\
                    PRG0_loc_B4BC:
PRG0:B4BC  A5 93         ld  a, [RAM_loc_0093 => READ RAM_loc_0093]
PRG0:B4BE  C9 09         cmp a, 9
PRG0:B4C0  F0 2F         beq PRG0_loc_B4F1 => TARGET PRG0_loc_B4F1"),
    (0xB4C2, "\
PRG0:B4C2  C9 00         cmp a, 0
PRG0:B4C4  F0 37         beq PRG0_loc_B4FD => TARGET PRG0_loc_B4FD"),
    (0xB4C6, "\
                    PRG0_loc_B4C6:
PRG0:B4C6  A5 D3         ld  a, [RAM_loc_00D3 => READ RAM_loc_00D3]
PRG0:B4C8  DD A0 07      cmp a, [RAM_loc_07A0 + x]
PRG0:B4CB  90 B1         bcc PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4CD, "\
PRG0:B4CD  D0 07         bne PRG0_loc_B4D6 => TARGET PRG0_loc_B4D6"),
    (0xB4CF, "\
PRG0:B4CF  A5 D2         ld  a, [RAM_loc_00D2 => READ RAM_loc_00D2]
PRG0:B4D1  DD 90 07      cmp a, [RAM_loc_0790 + x]
PRG0:B4D4  90 A8         bcc PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4D6, "\
                    PRG0_loc_B4D6:
PRG0:B4D6  A5 D1         ld  a, [RAM_loc_00D1 => READ RAM_loc_00D1]
PRG0:B4D8  DD A0 07      cmp a, [RAM_loc_07A0 + x]
PRG0:B4DB  90 09         bcc PRG0_loc_B4E6 => TARGET PRG0_loc_B4E6"),
    (0xB4DD, "\
PRG0:B4DD  D0 9F         bne PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4DF, "\
PRG0:B4DF  A5 D0         ld  a, [RAM_loc_00D0 => READ RAM_loc_00D0]
PRG0:B4E1  DD 90 07      cmp a, [RAM_loc_0790 + x]
PRG0:B4E4  B0 98         bcs PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4E6, "\
                    PRG0_loc_B4E6:
PRG0:B4E6  A9 00         li  a, 0
PRG0:B4E8  20 70 B9      jsr PRG0_loc_B970 => TARGET PRG0_loc_B970"),
    (0xB4EB, "\
PRG0:B4EB  20 B9 A6      jsr PRG0_loc_A6B9 => TARGET PRG0_loc_A6B9"),
    (0xB4EE, "\
PRG0:B4EE  4C 7E B4      jmp PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4F1, "\
                    PRG0_loc_B4F1:
PRG0:B4F1  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:B4F3  20 25 C0      jsr PRG0_loc_C025 => TARGET PRG0_loc_C025"),
    (0xB4F6, "\
PRG0:B4F6  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:B4F8  B0 CC         bcs PRG0_loc_B4C6 => TARGET PRG0_loc_B4C6"),
    (0xB4FA, "\
PRG0:B4FA  4C 7E B4      jmp PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB4FD, "\
                    PRG0_loc_B4FD:
PRG0:B4FD  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:B4FF  20 82 C0      jsr PRG0_loc_C082 => TARGET PRG0_loc_C082"),
    (0xB502, "\
PRG0:B502  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:B504  B0 C0         bcs PRG0_loc_B4C6 => TARGET PRG0_loc_B4C6"),
    (0xB506, "\
PRG0:B506  4C 7E B4      jmp PRG0_loc_B47E => TARGET PRG0_loc_B47E"),
    (0xB509, "\
                    PRG0_loc_B509:
PRG0:B509  8A            mov a, x
PRG0:B50A  48            psh a
PRG0:B50B  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:B50E  18            clr c
PRG0:B50F  69 0B         adc a, 11
PRG0:B511  85 CB         st  a, [RAM_loc_00CB => WRITE RAM_loc_00CB]
PRG0:B513  38            set c
PRG0:B514  E9 17         sbc a, 0x17
PRG0:B516  85 CA         st  a, [RAM_loc_00CA => WRITE RAM_loc_00CA]
PRG0:B518  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B51B  18            clr c
PRG0:B51C  69 0B         adc a, 11
PRG0:B51E  85 CE         st  a, [RAM_loc_00CE => WRITE RAM_loc_00CE]
PRG0:B520  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B523  69 00         adc a, 0
PRG0:B525  85 CF         st  a, [RAM_loc_00CF => WRITE RAM_loc_00CF]
PRG0:B527  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B52A  38            set c
PRG0:B52B  E9 0C         sbc a, 12
PRG0:B52D  85 CC         st  a, [RAM_loc_00CC => WRITE RAM_loc_00CC]
PRG0:B52F  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B532  E9 00         sbc a, 0
PRG0:B534  85 CD         st  a, [RAM_loc_00CD => WRITE RAM_loc_00CD]
PRG0:B536  A5 CB         ld  a, [RAM_loc_00CB => READ RAM_loc_00CB]
PRG0:B538  C5 54         cmp a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:B53A  90 46         bcc PRG0_loc_B582 => TARGET PRG0_loc_B582"),
    (0xB53C, "\
PRG0:B53C  A5 CA         ld  a, [RAM_loc_00CA => READ RAM_loc_00CA]
PRG0:B53E  C5 54         cmp a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:B540  B0 40         bcs PRG0_loc_B582 => TARGET PRG0_loc_B582"),
    (0xB542, "\
PRG0:B542  A5 CF         ld  a, [RAM_loc_00CF => READ RAM_loc_00CF]
PRG0:B544  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B546  90 3A         bcc PRG0_loc_B582 => TARGET PRG0_loc_B582"),
    (0xB548, "\
PRG0:B548  D0 06         bne PRG0_loc_B550 => TARGET PRG0_loc_B550"),
    (0xB54A, "\
PRG0:B54A  A5 CE         ld  a, [RAM_loc_00CE => READ RAM_loc_00CE]
PRG0:B54C  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B54E  90 32         bcc PRG0_loc_B582 => TARGET PRG0_loc_B582"),
    (0xB550, "\
                    PRG0_loc_B550:
PRG0:B550  A5 CD         ld  a, [RAM_loc_00CD => READ RAM_loc_00CD]
PRG0:B552  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B554  90 08         bcc PRG0_loc_B55E => TARGET PRG0_loc_B55E"),
    (0xB556, "\
PRG0:B556  D0 2A         bne PRG0_loc_B582 => TARGET PRG0_loc_B582"),
    (0xB558, "\
PRG0:B558  A5 CC         ld  a, [RAM_loc_00CC => READ RAM_loc_00CC]
PRG0:B55A  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B55C  B0 24         bcs PRG0_loc_B582 => TARGET PRG0_loc_B582"),
    (0xB55E, "\
                    PRG0_loc_B55E:
PRG0:B55E  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B561  C9 18         cmp a, 0x18
PRG0:B563  D0 18         bne PRG0_loc_B57D => TARGET PRG0_loc_B57D"),
    (0xB565, "\
PRG0:B565  A9 91         li  a, 0x91
PRG0:B567  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:B56A  A8            mov y, a
PRG0:B56B  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:B56E  9D 60 06      st  a, [RAM_loc_0660 + x]
PRG0:B571  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:B574  9D E7 06      st  a, [RAM_loc_06E7 + x]
PRG0:B577  20 C2 C6      jsr PRG0_loc_C6C2 => TARGET PRG0_loc_C6C2"),
    (0xB57A, "\
PRG0:B57A  4C 8E B5      jmp PRG0_loc_B58E => TARGET PRG0_loc_B58E"),
    (0xB57D, "\
                    PRG0_loc_B57D:
PRG0:B57D  A9 00         li  a, 0
PRG0:B57F  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xB582, "\
                    PRG0_loc_B582:
PRG0:B582  A2 00         li  x, 0"),
    (0xB584, "\
                    PRG0_loc_B584:
PRG0:B584  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B587  D0 08         bne PRG0_loc_B591 => TARGET PRG0_loc_B591"),
    (0xB589, "\
                    PRG0_loc_B589:
PRG0:B589  E8            inc x
PRG0:B58A  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:B58C  90 F6         bcc PRG0_loc_B584 => TARGET PRG0_loc_B584"),
    (0xB58E, "\
                    PRG0_loc_B58E:
PRG0:B58E  68            pul a
PRG0:B58F  AA            mov x, a
PRG0:B590  60            rts "),
    (0xB591, "\
                    PRG0_loc_B591:
PRG0:B591  C9 18         cmp a, 0x18
PRG0:B593  90 F4         bcc PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB595, "\
PRG0:B595  C9 A8         cmp a, 0xA8
PRG0:B597  B0 F0         bcs PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB599, "\
PRG0:B599  A5 CB         ld  a, [RAM_loc_00CB => READ RAM_loc_00CB]
PRG0:B59B  DD B0 07      cmp a, [RAM_loc_07B0 + x]
PRG0:B59E  90 E9         bcc PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5A0, "\
PRG0:B5A0  A5 CA         ld  a, [RAM_loc_00CA => READ RAM_loc_00CA]
PRG0:B5A2  DD B0 07      cmp a, [RAM_loc_07B0 + x]
PRG0:B5A5  B0 E2         bcs PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5A7, "\
PRG0:B5A7  A5 CF         ld  a, [RAM_loc_00CF => READ RAM_loc_00CF]
PRG0:B5A9  DD A0 07      cmp a, [RAM_loc_07A0 + x]
PRG0:B5AC  90 DB         bcc PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5AE, "\
PRG0:B5AE  D0 07         bne PRG0_loc_B5B7 => TARGET PRG0_loc_B5B7"),
    (0xB5B0, "\
PRG0:B5B0  A5 CE         ld  a, [RAM_loc_00CE => READ RAM_loc_00CE]
PRG0:B5B2  DD 90 07      cmp a, [RAM_loc_0790 + x]
PRG0:B5B5  90 D2         bcc PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5B7, "\
                    PRG0_loc_B5B7:
PRG0:B5B7  A5 CD         ld  a, [RAM_loc_00CD => READ RAM_loc_00CD]
PRG0:B5B9  DD A0 07      cmp a, [RAM_loc_07A0 + x]
PRG0:B5BC  90 09         bcc PRG0_loc_B5C7 => TARGET PRG0_loc_B5C7"),
    (0xB5BE, "\
PRG0:B5BE  D0 C9         bne PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5C0, "\
PRG0:B5C0  A5 CC         ld  a, [RAM_loc_00CC => READ RAM_loc_00CC]
PRG0:B5C2  DD 90 07      cmp a, [RAM_loc_0790 + x]
PRG0:B5C5  B0 C2         bcs PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5C7, "\
                    PRG0_loc_B5C7:
PRG0:B5C7  A9 00         li  a, 0
PRG0:B5C9  20 70 B9      jsr PRG0_loc_B970 => TARGET PRG0_loc_B970"),
    (0xB5CC, "\
PRG0:B5CC  20 B9 A6      jsr PRG0_loc_A6B9 => TARGET PRG0_loc_A6B9"),
    (0xB5CF, "\
PRG0:B5CF  4C 89 B5      jmp PRG0_loc_B589 => TARGET PRG0_loc_B589"),
    (0xB5D2, "\
                    PRG0_loc_B5D2:
PRG0:B5D2  DE E7 06      dec [RAM_loc_06E7 + x]
PRG0:B5D5  D0 21         bne PRG0_loc_B5F8 => TARGET PRG0_loc_B5F8"),
    (0xB5D7, "\
PRG0:B5D7  BD CC 06      ld  a, [RAM_loc_06CC + x]
PRG0:B5DA  18            clr c
PRG0:B5DB  69 02         adc a, 2
PRG0:B5DD  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:B5E0  A8            mov y, a
PRG0:B5E1  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:B5E4  D0 09         bne PRG0_loc_B5EF => TARGET PRG0_loc_B5EF"),
    (0xB5E6, "\
PRG0:B5E6  A9 00         li  a, 0
PRG0:B5E8  9D 60 06      st  a, [RAM_loc_0660 + x]
PRG0:B5EB  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:B5EE  60            rts "),
    (0xB5EF, "\
                    PRG0_loc_B5EF:
PRG0:B5EF  9D E7 06      st  a, [RAM_loc_06E7 + x]
PRG0:B5F2  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:B5F5  9D 60 06      st  a, [RAM_loc_0660 + x]"),
    (0xB5F8, "\
                    PRG0_loc_B5F8:
PRG0:B5F8  60            rts "),
    (0xB5F9, "\
                    PRG0_loc_B5F9:
PRG0:B5F9  A2 00         li  x, 0"),
    (0xB5FB, "\
                    PRG0_loc_B5FB:
PRG0:B5FB  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B5FE  D0 0C         bne PRG0_loc_B60C => TARGET PRG0_loc_B60C"),
    (0xB600, "\
                    PRG0_loc_B600:
PRG0:B600  E8            inc x
PRG0:B601  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:B603  90 F6         bcc PRG0_loc_B5FB => TARGET PRG0_loc_B5FB"),
    (0xB605, "\
PRG0:B605  60            rts "),
    (0xB606, "\
                    PRG0_loc_B606:
PRG0:B606  20 D2 B5      jsr PRG0_loc_B5D2 => TARGET PRG0_loc_B5D2"),
    (0xB609, "\
PRG0:B609  4C 00 B6      jmp PRG0_loc_B600 => TARGET PRG0_loc_B600"),
    (0xB60C, "\
                    PRG0_loc_B60C:
PRG0:B60C  C9 18         cmp a, 0x18
PRG0:B60E  90 F6         bcc PRG0_loc_B606 => TARGET PRG0_loc_B606"),
    (0xB610, "\
PRG0:B610  BD CC 06      ld  a, [RAM_loc_06CC + x]
PRG0:B613  C9 06         cmp a, 6
PRG0:B615  F0 5B         beq PRG0_loc_B672 => TARGET PRG0_loc_B672"),
    (0xB617, "\
PRG0:B617  90 2E         bcc PRG0_loc_B647 => TARGET PRG0_loc_B647"),
    (0xB619, "\
PRG0:B619  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B61C  D0 03         bne PRG0_loc_B621 => TARGET PRG0_loc_B621"),
    (0xB61E, "\
PRG0:B61E  DE 96 06      dec [RAM_loc_0696 => READ+WRITE RAM_loc_0696 + x]"),
    (0xB621, "\
                    PRG0_loc_B621:
PRG0:B621  DE 7B 06      dec [RAM_loc_067B => READ+WRITE RAM_loc_067B + x]
PRG0:B624  A9 09         li  a, 9
PRG0:B626  85 93         st  a, [RAM_loc_0093 => WRITE RAM_loc_0093]
PRG0:B628  20 AA B3      jsr PRG0_loc_B3AA => TARGET PRG0_loc_B3AA"),
    (0xB62B, "\
PRG0:B62B  DE E7 06      dec [RAM_loc_06E7 + x]
PRG0:B62E  D0 D0         bne PRG0_loc_B600 => TARGET PRG0_loc_B600"),
    (0xB630, "\
PRG0:B630  BD CC 06      ld  a, [RAM_loc_06CC + x]
PRG0:B633  C9 08         cmp a, 8
PRG0:B635  F0 4A         beq PRG0_loc_B681 => TARGET PRG0_loc_B681"),
    (0xB637, "\
PRG0:B637  DE 02 07      dec [RAM_loc_0702 + x]
PRG0:B63A  A9 06         li  a, 6
PRG0:B63C  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:B63F  A9 10         li  a, 0x10
PRG0:B641  9D E7 06      st  a, [RAM_loc_06E7 + x]
PRG0:B644  4C 00 B6      jmp PRG0_loc_B600 => TARGET PRG0_loc_B600"),
    (0xB647, "\
                    PRG0_loc_B647:
PRG0:B647  FE 7B 06      inc [RAM_loc_067B => READ+WRITE RAM_loc_067B + x]
PRG0:B64A  D0 03         bne PRG0_loc_B64F => TARGET PRG0_loc_B64F"),
    (0xB64C, "\
PRG0:B64C  FE 96 06      inc [RAM_loc_0696 => READ+WRITE RAM_loc_0696 + x]"),
    (0xB64F, "\
                    PRG0_loc_B64F:
PRG0:B64F  A9 00         li  a, 0
PRG0:B651  85 93         st  a, [RAM_loc_0093 => WRITE RAM_loc_0093]
PRG0:B653  20 AA B3      jsr PRG0_loc_B3AA => TARGET PRG0_loc_B3AA"),
    (0xB656, "\
PRG0:B656  DE E7 06      dec [RAM_loc_06E7 + x]
PRG0:B659  D0 A5         bne PRG0_loc_B600 => TARGET PRG0_loc_B600"),
    (0xB65B, "\
PRG0:B65B  BD CC 06      ld  a, [RAM_loc_06CC + x]
PRG0:B65E  C9 01         cmp a, 1
PRG0:B660  F0 1F         beq PRG0_loc_B681 => TARGET PRG0_loc_B681"),
    (0xB662, "\
PRG0:B662  FE 02 07      inc [RAM_loc_0702 + x]
PRG0:B665  A9 06         li  a, 6
PRG0:B667  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:B66A  A9 10         li  a, 0x10
PRG0:B66C  9D E7 06      st  a, [RAM_loc_06E7 + x]
PRG0:B66F  4C 00 B6      jmp PRG0_loc_B600 => TARGET PRG0_loc_B600"),
    (0xB672, "\
                    PRG0_loc_B672:
PRG0:B672  FE B1 06      inc [RAM_loc_06B1 => READ+WRITE RAM_loc_06B1 + x]
PRG0:B675  A9 06         li  a, 6
PRG0:B677  85 93         st  a, [RAM_loc_0093 => WRITE RAM_loc_0093]
PRG0:B679  20 09 B5      jsr PRG0_loc_B509 => TARGET PRG0_loc_B509"),
    (0xB67C, "\
PRG0:B67C  DE E7 06      dec [RAM_loc_06E7 + x]
PRG0:B67F  D0 4D         bne PRG0_loc_B6CE => TARGET PRG0_loc_B6CE"),
    (0xB681, "\
                    PRG0_loc_B681:
PRG0:B681  8A            mov a, x
PRG0:B682  48            psh a
PRG0:B683  BD CC 06      ld  a, [RAM_loc_06CC + x]
PRG0:B686  48            psh a
PRG0:B687  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B68A  48            psh a
PRG0:B68B  A9 00         li  a, 0
PRG0:B68D  9D 60 06      st  a, [RAM_loc_0660 + x]
PRG0:B690  BC B1 06      ld  y, [RAM_loc_06B1 + x]
PRG0:B693  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:B696  48            psh a
PRG0:B697  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:B69A  AA            mov x, a
PRG0:B69B  68            pul a
PRG0:B69C  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xB69F, "\
PRG0:B69F  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:B6A1  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:B6A3  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xB6A6, "\
PRG0:B6A6  68            pul a
PRG0:B6A7  09 80         or  a, 0x80
PRG0:B6A9  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xB6AC, "\
PRG0:B6AC  20 9C B2      jsr PRG0_loc_B29C => TARGET PRG0_loc_B29C"),
    (0xB6AF, "\
PRG0:B6AF  C9 1F         cmp a, 0x1F
PRG0:B6B1  D0 18         bne PRG0_loc_B6CB => TARGET PRG0_loc_B6CB"),
    (0xB6B3, "\
PRG0:B6B3  68            pul a
PRG0:B6B4  C9 06         cmp a, 6
PRG0:B6B6  D0 14         bne PRG0_loc_B6CC => TARGET PRG0_loc_B6CC"),
    (0xB6B8, "\
PRG0:B6B8  C8            inc y
PRG0:B6B9  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xB6BC, "\
PRG0:B6BC  C9 18         cmp a, 0x18
PRG0:B6BE  D0 0C         bne PRG0_loc_B6CC => TARGET PRG0_loc_B6CC"),
    (0xB6C0, "\
PRG0:B6C0  A9 11         li  a, 0x11
PRG0:B6C2  20 5F B2      jsr PRG0_loc_B25F => TARGET PRG0_loc_B25F"),
    (0xB6C5, "\
PRG0:B6C5  20 1D A7      jsr PRG0_loc_A71D => TARGET PRG0_loc_A71D"),
    (0xB6C8, "\
PRG0:B6C8  4C CC B6      jmp PRG0_loc_B6CC => TARGET PRG0_loc_B6CC"),
    (0xB6CB, "\
                    PRG0_loc_B6CB:
PRG0:B6CB  68            pul a"),
    (0xB6CC, "\
                    PRG0_loc_B6CC:
PRG0:B6CC  68            pul a
PRG0:B6CD  AA            mov x, a"),
    (0xB6CE, "\
                    PRG0_loc_B6CE:
PRG0:B6CE  4C 00 B6      jmp PRG0_loc_B600 => TARGET PRG0_loc_B600"),
    (0xB6D1, "\
                    PRG0_loc_B6D1:
PRG0:B6D1  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xB6D4, "\
PRG0:B6D4  C9 10         cmp a, 0x10
PRG0:B6D6  90 01         bcc PRG0_loc_B6D9 => TARGET PRG0_loc_B6D9"),
    (0xB6D8, "\
PRG0:B6D8  60            rts "),
    (0xB6D9, "\
                    PRG0_loc_B6D9:
PRG0:B6D9  8A            mov a, x
PRG0:B6DA  48            psh a
PRG0:B6DB  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:B6DD  84 0D         st  y, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:B6DF  A2 00         li  x, 0"),
    (0xB6E1, "\
                    PRG0_loc_B6E1:
PRG0:B6E1  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:B6E4  F0 64         beq PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB6E6, "\
PRG0:B6E6  C9 18         cmp a, 0x18
PRG0:B6E8  90 60         bcc PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB6EA, "\
PRG0:B6EA  BD CC 06      ld  a, [RAM_loc_06CC + x]
PRG0:B6ED  C9 06         cmp a, 6
PRG0:B6EF  F0 4F         beq PRG0_loc_B740 => TARGET PRG0_loc_B740"),
    (0xB6F1, "\
PRG0:B6F1  90 25         bcc PRG0_loc_B718 => TARGET PRG0_loc_B718"),
    (0xB6F3, "\
PRG0:B6F3  BD 02 07      ld  a, [RAM_loc_0702 + x]
PRG0:B6F6  C5 0C         cmp a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B6F8  D0 0A         bne PRG0_loc_B704 => TARGET PRG0_loc_B704"),
    (0xB6FA, "\
PRG0:B6FA  BD 1D 07      ld  a, [RAM_loc_071D + x]"),
    (0xB6FD, "\
                    PRG0_loc_B6FD:
PRG0:B6FD  C5 0D         cmp a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:B6FF  D0 49         bne PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB701, "\
PRG0:B701  4C 26 B7      jmp PRG0_loc_B726 => TARGET PRG0_loc_B726"),
    (0xB704, "\
                    PRG0_loc_B704:
PRG0:B704  38            set c
PRG0:B705  E9 01         sbc a, 1
PRG0:B707  C5 0C         cmp a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B709  D0 3F         bne PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB70B, "\
PRG0:B70B  BD 1D 07      ld  a, [RAM_loc_071D + x]
PRG0:B70E  C5 0D         cmp a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:B710  F0 14         beq PRG0_loc_B726 => TARGET PRG0_loc_B726"),
    (0xB712, "\
PRG0:B712  18            clr c
PRG0:B713  69 01         adc a, 1
PRG0:B715  4C FD B6      jmp PRG0_loc_B6FD => TARGET PRG0_loc_B6FD"),
    (0xB718, "\
                    PRG0_loc_B718:
PRG0:B718  BD 02 07      ld  a, [RAM_loc_0702 + x]
PRG0:B71B  C5 0C         cmp a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B71D  D0 0D         bne PRG0_loc_B72C => TARGET PRG0_loc_B72C"),
    (0xB71F, "\
PRG0:B71F  BD 1D 07      ld  a, [RAM_loc_071D + x]"),
    (0xB722, "\
                    PRG0_loc_B722:
PRG0:B722  C5 0D         cmp a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:B724  D0 24         bne PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB726, "\
                    PRG0_loc_B726:
PRG0:B726  38            set c
PRG0:B727  68            pul a
PRG0:B728  AA            mov x, a
PRG0:B729  A9 26         li  a, 0x26
PRG0:B72B  60            rts "),
    (0xB72C, "\
                    PRG0_loc_B72C:
PRG0:B72C  18            clr c
PRG0:B72D  69 01         adc a, 1
PRG0:B72F  C5 0C         cmp a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B731  D0 17         bne PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB733, "\
                    PRG0_loc_B733:
PRG0:B733  BD 1D 07      ld  a, [RAM_loc_071D + x]
PRG0:B736  C5 0D         cmp a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:B738  F0 EC         beq PRG0_loc_B726 => TARGET PRG0_loc_B726"),
    (0xB73A, "\
PRG0:B73A  18            clr c
PRG0:B73B  69 01         adc a, 1
PRG0:B73D  4C 22 B7      jmp PRG0_loc_B722 => TARGET PRG0_loc_B722"),
    (0xB740, "\
                    PRG0_loc_B740:
PRG0:B740  BD 02 07      ld  a, [RAM_loc_0702 + x]
PRG0:B743  C5 0C         cmp a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:B745  D0 03         bne PRG0_loc_B74A => TARGET PRG0_loc_B74A"),
    (0xB747, "\
PRG0:B747  4C 33 B7      jmp PRG0_loc_B733 => TARGET PRG0_loc_B733"),
    (0xB74A, "\
                    PRG0_loc_B74A:
PRG0:B74A  E8            inc x
PRG0:B74B  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:B74D  90 92         bcc PRG0_loc_B6E1 => TARGET PRG0_loc_B6E1"),
    (0xB74F, "\
PRG0:B74F  18            clr c
PRG0:B750  68            pul a
PRG0:B751  AA            mov x, a
PRG0:B752  60            rts "),
    (0xB753, "\
                    PRG0_loc_B753:
PRG0:B753  8A            mov a, x
PRG0:B754  48            psh a
PRG0:B755  0A            shl a
PRG0:B756  0A            shl a
PRG0:B757  0A            shl a
PRG0:B758  0A            shl a
PRG0:B759  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B75B  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:B75D  A9 00         li  a, 0
PRG0:B75F  2A            rol a
PRG0:B760  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B762  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:B764  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B766  38            set c
PRG0:B767  E9 0B         sbc a, 11
PRG0:B769  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B76B  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:B76D  E9 00         sbc a, 0
PRG0:B76F  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B771  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:B773  18            clr c
PRG0:B774  69 0C         adc a, 12
PRG0:B776  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:B778  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:B77A  69 00         adc a, 0
PRG0:B77C  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:B77E  98            mov a, y
PRG0:B77F  0A            shl a
PRG0:B780  0A            shl a
PRG0:B781  0A            shl a
PRG0:B782  0A            shl a
PRG0:B783  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:B785  E6 0B         inc [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:B787  38            set c
PRG0:B788  E9 04         sbc a, 4
PRG0:B78A  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]"),
    (0xB78C, "\
                    PRG0_loc_B78C:
PRG0:B78C  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:B78E  C5 0A         cmp a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:B790  90 26         bcc PRG0_loc_B7B8 => TARGET PRG0_loc_B7B8"),
    (0xB792, "\
PRG0:B792  C5 0B         cmp a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:B794  B0 22         bcs PRG0_loc_B7B8 => TARGET PRG0_loc_B7B8"),
    (0xB796, "\
PRG0:B796  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B798  C5 07         cmp a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:B79A  90 1C         bcc PRG0_loc_B7B8 => TARGET PRG0_loc_B7B8"),
    (0xB79C, "\
PRG0:B79C  D0 06         bne PRG0_loc_B7A4 => TARGET PRG0_loc_B7A4"),
    (0xB79E, "\
PRG0:B79E  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B7A0  C5 06         cmp a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B7A2  90 14         bcc PRG0_loc_B7B8 => TARGET PRG0_loc_B7B8"),
    (0xB7A4, "\
                    PRG0_loc_B7A4:
PRG0:B7A4  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:B7A6  C5 09         cmp a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:B7A8  90 08         bcc PRG0_loc_B7B2 => TARGET PRG0_loc_B7B2"),
    (0xB7AA, "\
PRG0:B7AA  D0 0C         bne PRG0_loc_B7B8 => TARGET PRG0_loc_B7B8"),
    (0xB7AC, "\
PRG0:B7AC  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:B7AE  C5 08         cmp a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:B7B0  B0 06         bcs PRG0_loc_B7B8 => TARGET PRG0_loc_B7B8"),
    (0xB7B2, "\
                    PRG0_loc_B7B2:
PRG0:B7B2  68            pul a
PRG0:B7B3  AA            mov x, a
PRG0:B7B4  A9 00         li  a, 0
PRG0:B7B6  38            set c
PRG0:B7B7  60            rts "),
    (0xB7B8, "\
                    PRG0_loc_B7B8:
PRG0:B7B8  A2 00         li  x, 0"),
    (0xB7BA, "\
                    PRG0_loc_B7BA:
PRG0:B7BA  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B7BD  D0 11         bne PRG0_loc_B7D0 => TARGET PRG0_loc_B7D0"),
    (0xB7BF, "\
                    PRG0_loc_B7BF:
PRG0:B7BF  E8            inc x
PRG0:B7C0  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:B7C2  90 F6         bcc PRG0_loc_B7BA => TARGET PRG0_loc_B7BA"),
    (0xB7C4, "\
PRG0:B7C4  68            pul a
PRG0:B7C5  AA            mov x, a
PRG0:B7C6  A9 FF         li  a, 0xFF
PRG0:B7C8  18            clr c
PRG0:B7C9  60            rts "),
    (0xB7CA, "\
                    PRG0_loc_B7CA:
PRG0:B7CA  68            pul a
PRG0:B7CB  AA            mov x, a
PRG0:B7CC  A9 01         li  a, 1
PRG0:B7CE  38            set c
PRG0:B7CF  60            rts "),
    (0xB7D0, "\
                    PRG0_loc_B7D0:
PRG0:B7D0  C9 A8         cmp a, 0xA8
PRG0:B7D2  F0 EB         beq PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB7D4, "\
PRG0:B7D4  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:B7D7  C5 0A         cmp a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:B7D9  90 E4         bcc PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB7DB, "\
PRG0:B7DB  C5 0B         cmp a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:B7DD  B0 E0         bcs PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB7DF, "\
PRG0:B7DF  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:B7E2  C5 07         cmp a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:B7E4  90 D9         bcc PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB7E6, "\
PRG0:B7E6  D0 07         bne PRG0_loc_B7EF => TARGET PRG0_loc_B7EF"),
    (0xB7E8, "\
PRG0:B7E8  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:B7EB  C5 06         cmp a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B7ED  90 D0         bcc PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB7EF, "\
                    PRG0_loc_B7EF:
PRG0:B7EF  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:B7F2  C5 09         cmp a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:B7F4  90 D4         bcc PRG0_loc_B7CA => TARGET PRG0_loc_B7CA"),
    (0xB7F6, "\
PRG0:B7F6  D0 C7         bne PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB7F8, "\
PRG0:B7F8  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:B7FB  C5 08         cmp a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:B7FD  90 CB         bcc PRG0_loc_B7CA => TARGET PRG0_loc_B7CA"),
    (0xB7FF, "\
PRG0:B7FF  4C BF B7      jmp PRG0_loc_B7BF => TARGET PRG0_loc_B7BF"),
    (0xB802, "\
                    PRG0_loc_B802:
PRG0:B802  8A            mov a, x
PRG0:B803  48            psh a
PRG0:B804  0A            shl a
PRG0:B805  0A            shl a
PRG0:B806  0A            shl a
PRG0:B807  0A            shl a
PRG0:B808  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B80A  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:B80C  A9 00         li  a, 0
PRG0:B80E  2A            rol a
PRG0:B80F  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B811  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:B813  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B815  38            set c
PRG0:B816  E9 04         sbc a, 4
PRG0:B818  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B81A  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:B81C  E9 00         sbc a, 0
PRG0:B81E  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B820  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:B822  18            clr c
PRG0:B823  69 05         adc a, 5
PRG0:B825  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:B827  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:B829  69 00         adc a, 0
PRG0:B82B  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]"),
    (0xB82D, "\
                    PRG0_loc_B82D:
PRG0:B82D  98            mov a, y
PRG0:B82E  0A            shl a
PRG0:B82F  0A            shl a
PRG0:B830  0A            shl a
PRG0:B831  0A            shl a
PRG0:B832  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:B834  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:B836  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:B838  38            set c
PRG0:B839  E9 0F         sbc a, 15
PRG0:B83B  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:B83D  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:B83F  18            clr c
PRG0:B840  69 11         adc a, 0x11
PRG0:B842  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:B844  4C 8C B7      jmp PRG0_loc_B78C => TARGET PRG0_loc_B78C"),
    (0xB847, "\
                    PRG0_loc_B847:
PRG0:B847  8A            mov a, x
PRG0:B848  48            psh a
PRG0:B849  0A            shl a
PRG0:B84A  0A            shl a
PRG0:B84B  0A            shl a
PRG0:B84C  0A            shl a
PRG0:B84D  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B84F  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:B851  A9 00         li  a, 0
PRG0:B853  2A            rol a
PRG0:B854  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B856  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:B858  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B85A  38            set c
PRG0:B85B  E9 04         sbc a, 4
PRG0:B85D  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B85F  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:B861  E9 00         sbc a, 0
PRG0:B863  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B865  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:B867  18            clr c
PRG0:B868  69 05         adc a, 5
PRG0:B86A  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:B86C  A5 09         ld  a, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:B86E  69 00         adc a, 0
PRG0:B870  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:B872  4C 2D B8      jmp PRG0_loc_B82D => TARGET PRG0_loc_B82D"),
    (0xB875, "\
                    PRG0_loc_B875:
PRG0:B875  A2 00         li  x, 0"),
    (0xB877, "\
                    PRG0_loc_B877:
PRG0:B877  8A            mov a, x
PRG0:B878  48            psh a
PRG0:B879  0A            shl a
PRG0:B87A  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B87C  A9 36         li  a, 0x36
PRG0:B87E  38            set c
PRG0:B87F  E5 06         sbc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B881  18            clr c
PRG0:B882  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:B884  0A            shl a
PRG0:B885  0A            shl a
PRG0:B886  D0 04         bne PRG0_loc_B88C => TARGET PRG0_loc_B88C"),
    (0xB888, "\
PRG0:B888  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:B88A  0A            shl a
PRG0:B88B  0A            shl a"),
    (0xB88C, "\
                    PRG0_loc_B88C:
PRG0:B88C  A8            mov y, a
PRG0:B88D  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B890  F0 48         beq PRG0_loc_B8DA => TARGET PRG0_loc_B8DA"),
    (0xB892, "\
PRG0:B892  C9 18         cmp a, 0x18
PRG0:B894  B0 04         bcs PRG0_loc_B89A => TARGET PRG0_loc_B89A"),
    (0xB896, "\
PRG0:B896  AA            mov x, a
PRG0:B897  4C C7 B8      jmp PRG0_loc_B8C7 => TARGET PRG0_loc_B8C7"),
    (0xB89A, "\
                    PRG0_loc_B89A:
PRG0:B89A  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B89C  BD D0 07      ld  a, [RAM_loc_07D0 + x]
PRG0:B89F  29 0C         and a, 12
PRG0:B8A1  4A            shr a
PRG0:B8A2  4A            shr a
PRG0:B8A3  C9 03         cmp a, 3
PRG0:B8A5  D0 02         bne PRG0_loc_B8A9 => TARGET PRG0_loc_B8A9"),
    (0xB8A7, "\
PRG0:B8A7  A9 01         li  a, 1"),
    (0xB8A9, "\
                    PRG0_loc_B8A9:
PRG0:B8A9  18            clr c
PRG0:B8AA  65 06         adc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B8AC  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B8AE  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B8B1  C9 A2         cmp a, 0xA2
PRG0:B8B3  90 05         bcc PRG0_loc_B8BA => TARGET PRG0_loc_B8BA"),
    (0xB8B5, "\
PRG0:B8B5  A6 06         ld  x, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B8B7  4C C7 B8      jmp PRG0_loc_B8C7 => TARGET PRG0_loc_B8C7"),
    (0xB8BA, "\
                    PRG0_loc_B8BA:
PRG0:B8BA  BD F0 07      ld  a, [RAM_loc_07F0 + x]
PRG0:B8BD  29 0F         and a, 15
PRG0:B8BF  C9 09         cmp a, 9
PRG0:B8C1  F0 26         beq PRG0_loc_B8E9 => TARGET PRG0_loc_B8E9"),
    (0xB8C3, "\
PRG0:B8C3  18            clr c
PRG0:B8C4  65 06         adc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B8C6  AA            mov x, a"),
    (0xB8C7, "\
                    PRG0_loc_B8C7:
PRG0:B8C7  A9 00         li  a, 0
PRG0:B8C9  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B8CB  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:B8CE  99 01 02      st  a, [RAM_loc_0201 + y]
PRG0:B8D1  18            clr c
PRG0:B8D2  69 02         adc a, 2
PRG0:B8D4  99 05 02      st  a, [RAM_loc_0205 + y]
PRG0:B8D7  4C FB B8      jmp PRG0_loc_B8FB => TARGET PRG0_loc_B8FB"),
    (0xB8DA, "\
                    PRG0_loc_B8DA:
PRG0:B8DA  68            pul a
PRG0:B8DB  A9 F8         li  a, 0xF8
PRG0:B8DD  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B8E0  99 04 02      st  a, [RAM_loc_0204 + y]"),
    (0xB8E3, "\
                    PRG0_loc_B8E3:
PRG0:B8E3  E8            inc x
PRG0:B8E4  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:B8E6  90 8F         bcc PRG0_loc_B877 => TARGET PRG0_loc_B877"),
    (0xB8E8, "\
PRG0:B8E8  60            rts "),
    (0xB8E9, "\
                    PRG0_loc_B8E9:
PRG0:B8E9  A9 40         li  a, 0x40
PRG0:B8EB  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:B8ED  A6 06         ld  x, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B8EF  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:B8F2  99 05 02      st  a, [RAM_loc_0205 + y]
PRG0:B8F5  18            clr c
PRG0:B8F6  69 02         adc a, 2
PRG0:B8F8  99 01 02      st  a, [RAM_loc_0201 + y]"),
    (0xB8FB, "\
                    PRG0_loc_B8FB:
PRG0:B8FB  BD D6 87      ld  a, [PRG0_loc_87D6 + x]
PRG0:B8FE  05 07         or  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:B900  99 02 02      st  a, [RAM_loc_0202 + y]
PRG0:B903  99 06 02      st  a, [RAM_loc_0206 + y]
PRG0:B906  68            pul a
PRG0:B907  AA            mov x, a
PRG0:B908  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:B90A  29 01         and a, 1
PRG0:B90C  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:B90E  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:B911  38            set c
PRG0:B912  E5 10         sbc a, [RAM_loc_0010 => READ RAM_loc_0010]
PRG0:B914  48            psh a
PRG0:B915  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:B918  E5 06         sbc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:B91A  90 1F         bcc PRG0_loc_B93B => TARGET PRG0_loc_B93B"),
    (0xB91C, "\
PRG0:B91C  D0 BC         bne PRG0_loc_B8DA => TARGET PRG0_loc_B8DA"),
    (0xB91E, "\
PRG0:B91E  68            pul a
PRG0:B91F  99 03 02      st  a, [RAM_loc_0203 + y]
PRG0:B922  C9 F8         cmp a, 0xF8
PRG0:B924  B0 39         bcs PRG0_loc_B95F => TARGET PRG0_loc_B95F"),
    (0xB926, "\
PRG0:B926  18            clr c
PRG0:B927  69 08         adc a, 8
PRG0:B929  99 07 02      st  a, [RAM_loc_0207 + y]
PRG0:B92C  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:B92F  38            set c
PRG0:B930  E9 01         sbc a, 1
PRG0:B932  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B935  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B938  4C E3 B8      jmp PRG0_loc_B8E3 => TARGET PRG0_loc_B8E3"),
    (0xB93B, "\
                    PRG0_loc_B93B:
PRG0:B93B  A9 F8         li  a, 0xF8
PRG0:B93D  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B940  68            pul a
PRG0:B941  C9 F8         cmp a, 0xF8
PRG0:B943  B0 08         bcs PRG0_loc_B94D => TARGET PRG0_loc_B94D"),
    (0xB945, "\
PRG0:B945  A9 F8         li  a, 0xF8
PRG0:B947  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B94A  4C E3 B8      jmp PRG0_loc_B8E3 => TARGET PRG0_loc_B8E3"),
    (0xB94D, "\
                    PRG0_loc_B94D:
PRG0:B94D  18            clr c
PRG0:B94E  69 08         adc a, 8
PRG0:B950  99 07 02      st  a, [RAM_loc_0207 + y]
PRG0:B953  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:B956  38            set c
PRG0:B957  E9 01         sbc a, 1
PRG0:B959  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B95C  4C E3 B8      jmp PRG0_loc_B8E3 => TARGET PRG0_loc_B8E3"),
    (0xB95F, "\
                    PRG0_loc_B95F:
PRG0:B95F  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:B962  38            set c
PRG0:B963  E9 01         sbc a, 1
PRG0:B965  99 00 02      st  a, [RAM_loc_0200 + y]
PRG0:B968  A9 F8         li  a, 0xF8
PRG0:B96A  99 04 02      st  a, [RAM_loc_0204 + y]
PRG0:B96D  4C E3 B8      jmp PRG0_loc_B8E3 => TARGET PRG0_loc_B8E3"),
    (0xB970, "\
                    PRG0_loc_B970:
PRG0:B970  A8            mov y, a
PRG0:B971  8A            mov a, x
PRG0:B972  48            psh a
PRG0:B973  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:B976  C9 87         cmp a, 0x87
PRG0:B978  90 38         bcc PRG0_loc_B9B2 => TARGET PRG0_loc_B9B2"),
    (0xB97A, "\
PRG0:B97A  C9 A5         cmp a, 0xA5
PRG0:B97C  90 16         bcc PRG0_loc_B994 => TARGET PRG0_loc_B994"),
    (0xB97E, "\
PRG0:B97E  C9 A8         cmp a, 0xA8
PRG0:B980  90 05         bcc PRG0_loc_B987 => TARGET PRG0_loc_B987"),
    (0xB982, "\
PRG0:B982  A0 1C         li  y, 0x1C
PRG0:B984  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB987, "\
                    PRG0_loc_B987:
PRG0:B987  98            mov a, y
PRG0:B988  F0 05         beq PRG0_loc_B98F => TARGET PRG0_loc_B98F"),
    (0xB98A, "\
PRG0:B98A  A0 10         li  y, 0x10
PRG0:B98C  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB98F, "\
                    PRG0_loc_B98F:
PRG0:B98F  A0 18         li  y, 0x18
PRG0:B991  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB994, "\
                    PRG0_loc_B994:
PRG0:B994  C9 A2         cmp a, 0xA2
PRG0:B996  90 0D         bcc PRG0_loc_B9A5 => TARGET PRG0_loc_B9A5"),
    (0xB998, "\
PRG0:B998  98            mov a, y
PRG0:B999  F0 05         beq PRG0_loc_B9A0 => TARGET PRG0_loc_B9A0"),
    (0xB99B, "\
PRG0:B99B  A0 14         li  y, 0x14
PRG0:B99D  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9A0, "\
                    PRG0_loc_B9A0:
PRG0:B9A0  A0 1C         li  y, 0x1C
PRG0:B9A2  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9A5, "\
                    PRG0_loc_B9A5:
PRG0:B9A5  98            mov a, y
PRG0:B9A6  F0 05         beq PRG0_loc_B9AD => TARGET PRG0_loc_B9AD"),
    (0xB9A8, "\
PRG0:B9A8  A0 20         li  y, 0x20
PRG0:B9AA  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9AD, "\
                    PRG0_loc_B9AD:
PRG0:B9AD  A0 28         li  y, 0x28
PRG0:B9AF  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9B2, "\
                    PRG0_loc_B9B2:
PRG0:B9B2  C9 6C         cmp a, 0x6C
PRG0:B9B4  90 16         bcc PRG0_loc_B9CC => TARGET PRG0_loc_B9CC"),
    (0xB9B6, "\
PRG0:B9B6  C9 7E         cmp a, 0x7E
PRG0:B9B8  90 05         bcc PRG0_loc_B9BF => TARGET PRG0_loc_B9BF"),
    (0xB9BA, "\
PRG0:B9BA  A0 24         li  y, 0x24
PRG0:B9BC  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9BF, "\
                    PRG0_loc_B9BF:
PRG0:B9BF  98            mov a, y
PRG0:B9C0  F0 05         beq PRG0_loc_B9C7 => TARGET PRG0_loc_B9C7"),
    (0xB9C2, "\
PRG0:B9C2  A0 14         li  y, 0x14
PRG0:B9C4  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9C7, "\
                    PRG0_loc_B9C7:
PRG0:B9C7  A0 1C         li  y, 0x1C
PRG0:B9C9  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9CC, "\
                    PRG0_loc_B9CC:
PRG0:B9CC  C9 51         cmp a, 0x51
PRG0:B9CE  90 19         bcc PRG0_loc_B9E9 => TARGET PRG0_loc_B9E9"),
    (0xB9D0, "\
PRG0:B9D0  98            mov a, y
PRG0:B9D1  F0 0E         beq PRG0_loc_B9E1 => TARGET PRG0_loc_B9E1"),
    (0xB9D3, "\
PRG0:B9D3  C9 01         cmp a, 1
PRG0:B9D5  F0 05         beq PRG0_loc_B9DC => TARGET PRG0_loc_B9DC"),
    (0xB9D7, "\
PRG0:B9D7  A0 08         li  y, 8
PRG0:B9D9  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9DC, "\
                    PRG0_loc_B9DC:
PRG0:B9DC  A0 0C         li  y, 12
PRG0:B9DE  4C E3 B9      jmp PRG0_loc_B9E3 => TARGET PRG0_loc_B9E3"),
    (0xB9E1, "\
                    PRG0_loc_B9E1:
PRG0:B9E1  A0 10         li  y, 0x10"),
    (0xB9E3, "\
                    PRG0_loc_B9E3:
PRG0:B9E3  20 F8 CE      jsr PRG0_loc_CEF8 => TARGET PRG0_loc_CEF8"),
    (0xB9E6, "\
PRG0:B9E6  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xB9E9, "\
                    PRG0_loc_B9E9:
PRG0:B9E9  68            pul a
PRG0:B9EA  AA            mov x, a
PRG0:B9EB  A9 11         li  a, 0x11
PRG0:B9ED  9D E0 07      st  a, [RAM_loc_07E0 + x]
PRG0:B9F0  A8            mov y, a
PRG0:B9F1  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:B9F4  9D 80 07      st  a, [RAM_loc_0780 + x]
PRG0:B9F7  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:B9FA  9D D0 07      st  a, [RAM_loc_07D0 + x]
PRG0:B9FD  60            rts "),
    (0xB9FE, "\
                    PRG0_loc_B9FE:
PRG0:B9FE  DE D0 07      dec [RAM_loc_07D0 + x]
PRG0:BA01  D0 21         bne PRG0_loc_BA24 => TARGET PRG0_loc_BA24"),
    (0xBA03, "\
PRG0:BA03  BD E0 07      ld  a, [RAM_loc_07E0 + x]
PRG0:BA06  18            clr c
PRG0:BA07  69 02         adc a, 2
PRG0:BA09  9D E0 07      st  a, [RAM_loc_07E0 + x]
PRG0:BA0C  A8            mov y, a
PRG0:BA0D  B9 67 84      ld  a, [PRG0_loc_8467 + y]
PRG0:BA10  D0 09         bne PRG0_loc_BA1B => TARGET PRG0_loc_BA1B"),
    (0xBA12, "\
PRG0:BA12  A9 00         li  a, 0
PRG0:BA14  9D 80 07      st  a, [RAM_loc_0780 + x]
PRG0:BA17  9D E0 07      st  a, [RAM_loc_07E0 + x]
PRG0:BA1A  60            rts "),
    (0xBA1B, "\
                    PRG0_loc_BA1B:
PRG0:BA1B  9D D0 07      st  a, [RAM_loc_07D0 + x]
PRG0:BA1E  B9 66 84      ld  a, [PRG0_loc_8466 + y]
PRG0:BA21  9D 80 07      st  a, [RAM_loc_0780 + x]"),
    (0xBA24, "\
                    PRG0_loc_BA24:
PRG0:BA24  60            rts "),
    (0xBA25, "\
                    PRG0_loc_BA25:
PRG0:BA25  A2 00         li  x, 0"),
    (0xBA27, "\
                    PRG0_loc_BA27:
PRG0:BA27  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BA2A  D0 06         bne PRG0_loc_BA32 => TARGET PRG0_loc_BA32"),
    (0xBA2C, "\
                    PRG0_loc_BA2C:
PRG0:BA2C  E8            inc x
PRG0:BA2D  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:BA2F  90 F6         bcc PRG0_loc_BA27 => TARGET PRG0_loc_BA27"),
    (0xBA31, "\
PRG0:BA31  60            rts "),
    (0xBA32, "\
                    PRG0_loc_BA32:
PRG0:BA32  C9 18         cmp a, 0x18
PRG0:BA34  90 1E         bcc PRG0_loc_BA54 => TARGET PRG0_loc_BA54"),
    (0xBA36, "\
PRG0:BA36  BD E0 07      ld  a, [RAM_loc_07E0 + x]
PRG0:BA39  D0 1F         bne PRG0_loc_BA5A => TARGET PRG0_loc_BA5A"),
    (0xBA3B, "\
PRG0:BA3B  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BA3E  C9 87         cmp a, 0x87
PRG0:BA40  90 38         bcc PRG0_loc_BA7A => TARGET PRG0_loc_BA7A"),
    (0xBA42, "\
PRG0:BA42  C9 A5         cmp a, 0xA5
PRG0:BA44  90 07         bcc PRG0_loc_BA4D => TARGET PRG0_loc_BA4D"),
    (0xBA46, "\
PRG0:BA46  C9 A8         cmp a, 0xA8
PRG0:BA48  90 58         bcc PRG0_loc_BAA2 => TARGET PRG0_loc_BAA2"),
    (0xBA4A, "\
PRG0:BA4A  4C AF BA      jmp PRG0_loc_BAAF => TARGET PRG0_loc_BAAF"),
    (0xBA4D, "\
                    PRG0_loc_BA4D:
PRG0:BA4D  C9 A2         cmp a, 0xA2
PRG0:BA4F  90 37         bcc PRG0_loc_BA88 => TARGET PRG0_loc_BA88"),
    (0xBA51, "\
PRG0:BA51  4C 9B BA      jmp PRG0_loc_BA9B => TARGET PRG0_loc_BA9B"),
    (0xBA54, "\
                    PRG0_loc_BA54:
PRG0:BA54  20 FE B9      jsr PRG0_loc_B9FE => TARGET PRG0_loc_B9FE"),
    (0xBA57, "\
PRG0:BA57  4C 2C BA      jmp PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBA5A, "\
                    PRG0_loc_BA5A:
PRG0:BA5A  DE E0 07      dec [RAM_loc_07E0 => READ+WRITE RAM_loc_07E0 + x]
PRG0:BA5D  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BA60  C9 A8         cmp a, 0xA8
PRG0:BA62  F0 C8         beq PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBA64, "\
PRG0:BA64  8A            mov a, x
PRG0:BA65  48            psh a
PRG0:BA66  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BA69  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BA6C  48            psh a
PRG0:BA6D  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BA70  AA            mov x, a
PRG0:BA71  68            pul a
PRG0:BA72  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xBA75, "\
PRG0:BA75  68            pul a
PRG0:BA76  AA            mov x, a"),
    (0xBA77, "\
                    PRG0_loc_BA77:
PRG0:BA77  4C 2C BA      jmp PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBA7A, "\
                    PRG0_loc_BA7A:
PRG0:BA7A  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BA7D  29 20         and a, 0x20
PRG0:BA7F  D0 07         bne PRG0_loc_BA88 => TARGET PRG0_loc_BA88"),
    (0xBA81, "\
PRG0:BA81  8A            mov a, x
PRG0:BA82  45 13         xor a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:BA84  29 01         and a, 1
PRG0:BA86  D0 A4         bne PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBA88, "\
                    PRG0_loc_BA88:
PRG0:BA88  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BA8B  29 10         and a, 0x10
PRG0:BA8D  D0 06         bne PRG0_loc_BA95 => TARGET PRG0_loc_BA95"),
    (0xBA8F, "\
PRG0:BA8F  20 B6 BB      jsr PRG0_loc_BBB6 => TARGET PRG0_loc_BBB6"),
    (0xBA92, "\
PRG0:BA92  4C 2C BA      jmp PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBA95, "\
                    PRG0_loc_BA95:
PRG0:BA95  20 C2 BA      jsr PRG0_loc_BAC2 => TARGET PRG0_loc_BAC2"),
    (0xBA98, "\
PRG0:BA98  4C 2C BA      jmp PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBA9B, "\
                    PRG0_loc_BA9B:
PRG0:BA9B  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BA9E  29 20         and a, 0x20
PRG0:BAA0  D0 07         bne PRG0_loc_BAA9 => TARGET PRG0_loc_BAA9"),
    (0xBAA2, "\
                    PRG0_loc_BAA2:
PRG0:BAA2  8A            mov a, x
PRG0:BAA3  45 13         xor a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:BAA5  29 01         and a, 1
PRG0:BAA7  D0 83         bne PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBAA9, "\
                    PRG0_loc_BAA9:
PRG0:BAA9  20 AA BC      jsr PRG0_loc_BCAA => TARGET PRG0_loc_BCAA"),
    (0xBAAC, "\
PRG0:BAAC  4C 2C BA      jmp PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBAAF, "\
                    PRG0_loc_BAAF:
PRG0:BAAF  8A            mov a, x
PRG0:BAB0  29 03         and a, 3
PRG0:BAB2  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:BAB4  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:BAB6  29 03         and a, 3
PRG0:BAB8  C5 06         cmp a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:BABA  D0 BB         bne PRG0_loc_BA77 => TARGET PRG0_loc_BA77"),
    (0xBABC, "\
PRG0:BABC  20 FB BC      jsr PRG0_loc_BCFB => TARGET PRG0_loc_BCFB"),
    (0xBABF, "\
PRG0:BABF  4C 2C BA      jmp PRG0_loc_BA2C => TARGET PRG0_loc_BA2C"),
    (0xBAC2, "\
                    PRG0_loc_BAC2:
PRG0:BAC2  FE D0 07      inc [RAM_loc_07D0 + x]
PRG0:BAC5  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BAC8  29 0F         and a, 15
PRG0:BACA  C9 06         cmp a, 6
PRG0:BACC  90 7C         bcc PRG0_loc_BB4A => TARGET PRG0_loc_BB4A"),
    (0xBACE, "\
PRG0:BACE  F0 34         beq PRG0_loc_BB04 => TARGET PRG0_loc_BB04"),
    (0xBAD0, "\
PRG0:BAD0  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BAD2  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BAD5  29 80         and a, 0x80
PRG0:BAD7  D0 19         bne PRG0_loc_BAF2 => TARGET PRG0_loc_BAF2"),
    (0xBAD9, "\
PRG0:BAD9  20 66 BF      jsr PRG0_loc_BF66 => TARGET PRG0_loc_BF66"),
    (0xBADC, "\
PRG0:BADC  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BADE  B0 12         bcs PRG0_loc_BAF2 => TARGET PRG0_loc_BAF2"),
    (0xBAE0, "\
PRG0:BAE0  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BAE3  29 40         and a, 0x40
PRG0:BAE5  F0 51         beq PRG0_loc_BB38 => TARGET PRG0_loc_BB38"),
    (0xBAE7, "\
PRG0:BAE7  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BAEA  29 F0         and a, 0xF0
PRG0:BAEC  09 89         or  a, 0x89
PRG0:BAEE  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BAF1  60            rts "),
    (0xBAF2, "\
                    PRG0_loc_BAF2:
PRG0:BAF2  20 82 BE      jsr PRG0_loc_BE82 => TARGET PRG0_loc_BE82"),
    (0xBAF5, "\
PRG0:BAF5  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BAF7  90 48         bcc PRG0_loc_BB41 => TARGET PRG0_loc_BB41"),
    (0xBAF9, "\
PRG0:BAF9  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BAFC  29 70         and a, 0x70
PRG0:BAFE  09 06         or  a, 6
PRG0:BB00  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB03  60            rts "),
    (0xBB04, "\
                    PRG0_loc_BB04:
PRG0:BB04  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BB06  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB09  29 80         and a, 0x80
PRG0:BB0B  D0 19         bne PRG0_loc_BB26 => TARGET PRG0_loc_BB26"),
    (0xBB0D, "\
PRG0:BB0D  20 82 BE      jsr PRG0_loc_BE82 => TARGET PRG0_loc_BE82"),
    (0xBB10, "\
PRG0:BB10  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BB12  B0 12         bcs PRG0_loc_BB26 => TARGET PRG0_loc_BB26"),
    (0xBB14, "\
PRG0:BB14  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB17  29 40         and a, 0x40
PRG0:BB19  F0 1D         beq PRG0_loc_BB38 => TARGET PRG0_loc_BB38"),
    (0xBB1B, "\
PRG0:BB1B  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB1E  29 F0         and a, 0xF0
PRG0:BB20  09 86         or  a, 0x86
PRG0:BB22  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB25  60            rts "),
    (0xBB26, "\
                    PRG0_loc_BB26:
PRG0:BB26  20 C2 BF      jsr PRG0_loc_BFC2 => TARGET PRG0_loc_BFC2"),
    (0xBB29, "\
PRG0:BB29  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BB2B  90 14         bcc PRG0_loc_BB41 => TARGET PRG0_loc_BB41"),
    (0xBB2D, "\
PRG0:BB2D  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB30  29 70         and a, 0x70
PRG0:BB32  09 00         or  a, 0
PRG0:BB34  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB37  60            rts "),
    (0xBB38, "\
                    PRG0_loc_BB38:
PRG0:BB38  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB3B  09 40         or  a, 0x40
PRG0:BB3D  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB40  60            rts "),
    (0xBB41, "\
                    PRG0_loc_BB41:
PRG0:BB41  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB44  29 BF         and a, 0xBF
PRG0:BB46  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB49  60            rts "),
    (0xBB4A, "\
                    PRG0_loc_BB4A:
PRG0:BB4A  C9 03         cmp a, 3
PRG0:BB4C  B0 34         bcs PRG0_loc_BB82 => TARGET PRG0_loc_BB82"),
    (0xBB4E, "\
PRG0:BB4E  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BB50  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB53  29 80         and a, 0x80
PRG0:BB55  D0 19         bne PRG0_loc_BB70 => TARGET PRG0_loc_BB70"),
    (0xBB57, "\
PRG0:BB57  20 C2 BF      jsr PRG0_loc_BFC2 => TARGET PRG0_loc_BFC2"),
    (0xBB5A, "\
PRG0:BB5A  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BB5C  B0 12         bcs PRG0_loc_BB70 => TARGET PRG0_loc_BB70"),
    (0xBB5E, "\
PRG0:BB5E  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB61  29 40         and a, 0x40
PRG0:BB63  F0 D3         beq PRG0_loc_BB38 => TARGET PRG0_loc_BB38"),
    (0xBB65, "\
PRG0:BB65  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB68  29 F0         and a, 0xF0
PRG0:BB6A  09 80         or  a, 0x80
PRG0:BB6C  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB6F  60            rts "),
    (0xBB70, "\
                    PRG0_loc_BB70:
PRG0:BB70  20 F2 BE      jsr PRG0_loc_BEF2 => TARGET PRG0_loc_BEF2"),
    (0xBB73, "\
PRG0:BB73  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BB75  90 CA         bcc PRG0_loc_BB41 => TARGET PRG0_loc_BB41"),
    (0xBB77, "\
PRG0:BB77  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB7A  29 70         and a, 0x70
PRG0:BB7C  09 03         or  a, 3
PRG0:BB7E  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BB81  60            rts "),
    (0xBB82, "\
                    PRG0_loc_BB82:
PRG0:BB82  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BB84  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB87  29 80         and a, 0x80
PRG0:BB89  D0 19         bne PRG0_loc_BBA4 => TARGET PRG0_loc_BBA4"),
    (0xBB8B, "\
PRG0:BB8B  20 F2 BE      jsr PRG0_loc_BEF2 => TARGET PRG0_loc_BEF2"),
    (0xBB8E, "\
PRG0:BB8E  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BB90  B0 12         bcs PRG0_loc_BBA4 => TARGET PRG0_loc_BBA4"),
    (0xBB92, "\
PRG0:BB92  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB95  29 40         and a, 0x40
PRG0:BB97  F0 9F         beq PRG0_loc_BB38 => TARGET PRG0_loc_BB38"),
    (0xBB99, "\
PRG0:BB99  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BB9C  29 F0         and a, 0xF0
PRG0:BB9E  09 83         or  a, 0x83
PRG0:BBA0  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BBA3  60            rts "),
    (0xBBA4, "\
                    PRG0_loc_BBA4:
PRG0:BBA4  20 66 BF      jsr PRG0_loc_BF66 => TARGET PRG0_loc_BF66"),
    (0xBBA7, "\
PRG0:BBA7  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BBA9  90 96         bcc PRG0_loc_BB41 => TARGET PRG0_loc_BB41"),
    (0xBBAB, "\
PRG0:BBAB  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBAE  29 70         and a, 0x70
PRG0:BBB0  09 09         or  a, 9
PRG0:BBB2  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BBB5  60            rts "),
    (0xBBB6, "\
                    PRG0_loc_BBB6:
PRG0:BBB6  FE D0 07      inc [RAM_loc_07D0 + x]
PRG0:BBB9  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBBC  29 0F         and a, 15
PRG0:BBBE  C9 06         cmp a, 6
PRG0:BBC0  90 7C         bcc PRG0_loc_BC3E => TARGET PRG0_loc_BC3E"),
    (0xBBC2, "\
PRG0:BBC2  F0 34         beq PRG0_loc_BBF8 => TARGET PRG0_loc_BBF8"),
    (0xBBC4, "\
PRG0:BBC4  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BBC6  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBC9  29 80         and a, 0x80
PRG0:BBCB  D0 19         bne PRG0_loc_BBE6 => TARGET PRG0_loc_BBE6"),
    (0xBBCD, "\
PRG0:BBCD  20 C2 BF      jsr PRG0_loc_BFC2 => TARGET PRG0_loc_BFC2"),
    (0xBBD0, "\
PRG0:BBD0  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BBD2  B0 12         bcs PRG0_loc_BBE6 => TARGET PRG0_loc_BBE6"),
    (0xBBD4, "\
PRG0:BBD4  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBD7  29 40         and a, 0x40
PRG0:BBD9  F0 51         beq PRG0_loc_BC2C => TARGET PRG0_loc_BC2C"),
    (0xBBDB, "\
PRG0:BBDB  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBDE  29 F0         and a, 0xF0
PRG0:BBE0  09 89         or  a, 0x89
PRG0:BBE2  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BBE5  60            rts "),
    (0xBBE6, "\
                    PRG0_loc_BBE6:
PRG0:BBE6  20 82 BE      jsr PRG0_loc_BE82 => TARGET PRG0_loc_BE82"),
    (0xBBE9, "\
PRG0:BBE9  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BBEB  90 48         bcc PRG0_loc_BC35 => TARGET PRG0_loc_BC35"),
    (0xBBED, "\
PRG0:BBED  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBF0  29 70         and a, 0x70
PRG0:BBF2  09 03         or  a, 3
PRG0:BBF4  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BBF7  60            rts "),
    (0xBBF8, "\
                    PRG0_loc_BBF8:
PRG0:BBF8  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BBFA  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BBFD  29 80         and a, 0x80
PRG0:BBFF  D0 19         bne PRG0_loc_BC1A => TARGET PRG0_loc_BC1A"),
    (0xBC01, "\
PRG0:BC01  20 F2 BE      jsr PRG0_loc_BEF2 => TARGET PRG0_loc_BEF2"),
    (0xBC04, "\
PRG0:BC04  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BC06  B0 12         bcs PRG0_loc_BC1A => TARGET PRG0_loc_BC1A"),
    (0xBC08, "\
PRG0:BC08  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC0B  29 40         and a, 0x40
PRG0:BC0D  F0 1D         beq PRG0_loc_BC2C => TARGET PRG0_loc_BC2C"),
    (0xBC0F, "\
PRG0:BC0F  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC12  29 F0         and a, 0xF0
PRG0:BC14  09 86         or  a, 0x86
PRG0:BC16  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC19  60            rts "),
    (0xBC1A, "\
                    PRG0_loc_BC1A:
PRG0:BC1A  20 C2 BF      jsr PRG0_loc_BFC2 => TARGET PRG0_loc_BFC2"),
    (0xBC1D, "\
PRG0:BC1D  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BC1F  90 14         bcc PRG0_loc_BC35 => TARGET PRG0_loc_BC35"),
    (0xBC21, "\
PRG0:BC21  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC24  29 70         and a, 0x70
PRG0:BC26  09 09         or  a, 9
PRG0:BC28  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC2B  60            rts "),
    (0xBC2C, "\
                    PRG0_loc_BC2C:
PRG0:BC2C  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC2F  09 40         or  a, 0x40
PRG0:BC31  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC34  60            rts "),
    (0xBC35, "\
                    PRG0_loc_BC35:
PRG0:BC35  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC38  29 BF         and a, 0xBF
PRG0:BC3A  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC3D  60            rts "),
    (0xBC3E, "\
                    PRG0_loc_BC3E:
PRG0:BC3E  C9 03         cmp a, 3
PRG0:BC40  B0 34         bcs PRG0_loc_BC76 => TARGET PRG0_loc_BC76"),
    (0xBC42, "\
PRG0:BC42  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BC44  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC47  29 80         and a, 0x80
PRG0:BC49  D0 19         bne PRG0_loc_BC64 => TARGET PRG0_loc_BC64"),
    (0xBC4B, "\
PRG0:BC4B  20 66 BF      jsr PRG0_loc_BF66 => TARGET PRG0_loc_BF66"),
    (0xBC4E, "\
PRG0:BC4E  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BC50  B0 12         bcs PRG0_loc_BC64 => TARGET PRG0_loc_BC64"),
    (0xBC52, "\
PRG0:BC52  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC55  29 40         and a, 0x40
PRG0:BC57  F0 D3         beq PRG0_loc_BC2C => TARGET PRG0_loc_BC2C"),
    (0xBC59, "\
PRG0:BC59  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC5C  29 F0         and a, 0xF0
PRG0:BC5E  09 80         or  a, 0x80
PRG0:BC60  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC63  60            rts "),
    (0xBC64, "\
                    PRG0_loc_BC64:
PRG0:BC64  20 F2 BE      jsr PRG0_loc_BEF2 => TARGET PRG0_loc_BEF2"),
    (0xBC67, "\
PRG0:BC67  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BC69  90 CA         bcc PRG0_loc_BC35 => TARGET PRG0_loc_BC35"),
    (0xBC6B, "\
PRG0:BC6B  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC6E  29 70         and a, 0x70
PRG0:BC70  09 06         or  a, 6
PRG0:BC72  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC75  60            rts "),
    (0xBC76, "\
                    PRG0_loc_BC76:
PRG0:BC76  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BC78  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC7B  29 80         and a, 0x80
PRG0:BC7D  D0 19         bne PRG0_loc_BC98 => TARGET PRG0_loc_BC98"),
    (0xBC7F, "\
PRG0:BC7F  20 82 BE      jsr PRG0_loc_BE82 => TARGET PRG0_loc_BE82"),
    (0xBC82, "\
PRG0:BC82  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BC84  B0 12         bcs PRG0_loc_BC98 => TARGET PRG0_loc_BC98"),
    (0xBC86, "\
PRG0:BC86  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC89  29 40         and a, 0x40
PRG0:BC8B  F0 9F         beq PRG0_loc_BC2C => TARGET PRG0_loc_BC2C"),
    (0xBC8D, "\
PRG0:BC8D  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BC90  29 F0         and a, 0xF0
PRG0:BC92  09 83         or  a, 0x83
PRG0:BC94  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BC97  60            rts "),
    (0xBC98, "\
                    PRG0_loc_BC98:
PRG0:BC98  20 66 BF      jsr PRG0_loc_BF66 => TARGET PRG0_loc_BF66"),
    (0xBC9B, "\
PRG0:BC9B  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BC9D  90 96         bcc PRG0_loc_BC35 => TARGET PRG0_loc_BC35"),
    (0xBC9F, "\
PRG0:BC9F  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BCA2  29 70         and a, 0x70
PRG0:BCA4  09 00         or  a, 0
PRG0:BCA6  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BCA9  60            rts "),
    (0xBCAA, "\
                    PRG0_loc_BCAA:
PRG0:BCAA  FE D0 07      inc [RAM_loc_07D0 + x]
PRG0:BCAD  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BCB0  29 0F         and a, 15
PRG0:BCB2  C9 06         cmp a, 6
PRG0:BCB4  90 2D         bcc PRG0_loc_BCE3 => TARGET PRG0_loc_BCE3"),
    (0xBCB6, "\
PRG0:BCB6  F0 0A         beq PRG0_loc_BCC2 => TARGET PRG0_loc_BCC2"),
    (0xBCB8, "\
PRG0:BCB8  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BCBA  20 82 BE      jsr PRG0_loc_BE82 => TARGET PRG0_loc_BE82"),
    (0xBCBD, "\
PRG0:BCBD  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BCBF  B0 0B         bcs PRG0_loc_BCCC => TARGET PRG0_loc_BCCC"),
    (0xBCC1, "\
PRG0:BCC1  60            rts "),
    (0xBCC2, "\
                    PRG0_loc_BCC2:
PRG0:BCC2  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BCC4  20 C2 BF      jsr PRG0_loc_BFC2 => TARGET PRG0_loc_BFC2"),
    (0xBCC7, "\
PRG0:BCC7  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BCC9  B0 01         bcs PRG0_loc_BCCC => TARGET PRG0_loc_BCCC"),
    (0xBCCB, "\
PRG0:BCCB  60            rts "),
    (0xBCCC, "\
                    PRG0_loc_BCCC:
PRG0:BCCC  20 F0 C0      jsr PRG0_loc_C0F0 => TARGET PRG0_loc_C0F0"),
    (0xBCCF, "\
PRG0:BCCF  29 03         and a, 3
PRG0:BCD1  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:BCD3  0A            shl a
PRG0:BCD4  65 06         adc a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:BCD6  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:BCD8  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BCDB  29 F0         and a, 0xF0
PRG0:BCDD  05 06         or  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:BCDF  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BCE2  60            rts "),
    (0xBCE3, "\
                    PRG0_loc_BCE3:
PRG0:BCE3  C9 03         cmp a, 3
PRG0:BCE5  B0 0A         bcs PRG0_loc_BCF1 => TARGET PRG0_loc_BCF1"),
    (0xBCE7, "\
PRG0:BCE7  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BCE9  20 F2 BE      jsr PRG0_loc_BEF2 => TARGET PRG0_loc_BEF2"),
    (0xBCEC, "\
PRG0:BCEC  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BCEE  B0 DC         bcs PRG0_loc_BCCC => TARGET PRG0_loc_BCCC"),
    (0xBCF0, "\
PRG0:BCF0  60            rts "),
    (0xBCF1, "\
                    PRG0_loc_BCF1:
PRG0:BCF1  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BCF3  20 66 BF      jsr PRG0_loc_BF66 => TARGET PRG0_loc_BF66"),
    (0xBCF6, "\
PRG0:BCF6  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BCF8  B0 D2         bcs PRG0_loc_BCCC => TARGET PRG0_loc_BCCC"),
    (0xBCFA, "\
PRG0:BCFA  60            rts "),
    (0xBCFB, "\
                    PRG0_loc_BCFB:
PRG0:BCFB  FE D0 07      inc [RAM_loc_07D0 + x]
PRG0:BCFE  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:BD00  C9 F8         cmp a, 0xF8
PRG0:BD02  90 01         bcc PRG0_loc_BD05 => TARGET PRG0_loc_BD05"),
    (0xBD04, "\
PRG0:BD04  60            rts "),
    (0xBD05, "\
                    PRG0_loc_BD05:
PRG0:BD05  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:BD08  C5 54         cmp a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:BD0A  F0 0B         beq PRG0_loc_BD17 => TARGET PRG0_loc_BD17"),
    (0xBD0C, "\
PRG0:BD0C  90 06         bcc PRG0_loc_BD14 => TARGET PRG0_loc_BD14"),
    (0xBD0E, "\
PRG0:BD0E  DE B0 07      dec [RAM_loc_07B0 + x]
PRG0:BD11  4C 17 BD      jmp PRG0_loc_BD17 => TARGET PRG0_loc_BD17"),
    (0xBD14, "\
                    PRG0_loc_BD14:
PRG0:BD14  FE B0 07      inc [RAM_loc_07B0 + x]"),
    (0xBD17, "\
                    PRG0_loc_BD17:
PRG0:BD17  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BD1A  C5 53         cmp a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:BD1C  F0 15         beq PRG0_loc_BD33 => TARGET PRG0_loc_BD33"),
    (0xBD1E, "\
PRG0:BD1E  90 1C         bcc PRG0_loc_BD3C => TARGET PRG0_loc_BD3C"),
    (0xBD20, "\
                    PRG0_loc_BD20:
PRG0:BD20  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BD23  D0 03         bne PRG0_loc_BD28 => TARGET PRG0_loc_BD28"),
    (0xBD25, "\
PRG0:BD25  DE A0 07      dec [RAM_loc_07A0 + x]"),
    (0xBD28, "\
                    PRG0_loc_BD28:
PRG0:BD28  DE 90 07      dec [RAM_loc_0790 + x]"),
    (0xBD2B, "\
                    PRG0_loc_BD2B:
PRG0:BD2B  86 A6         st  x, [RAM_loc_00A6 => WRITE RAM_loc_00A6]
PRG0:BD2D  20 47 BD      jsr PRG0_loc_BD47 => TARGET PRG0_loc_BD47"),
    (0xBD30, "\
PRG0:BD30  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BD32  60            rts "),
    (0xBD33, "\
                    PRG0_loc_BD33:
PRG0:BD33  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BD36  C5 52         cmp a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:BD38  F0 F1         beq PRG0_loc_BD2B => TARGET PRG0_loc_BD2B"),
    (0xBD3A, "\
PRG0:BD3A  B0 E4         bcs PRG0_loc_BD20 => TARGET PRG0_loc_BD20"),
    (0xBD3C, "\
                    PRG0_loc_BD3C:
PRG0:BD3C  FE 90 07      inc [RAM_loc_0790 + x]
PRG0:BD3F  D0 EA         bne PRG0_loc_BD2B => TARGET PRG0_loc_BD2B"),
    (0xBD41, "\
PRG0:BD41  FE A0 07      inc [RAM_loc_07A0 + x]
PRG0:BD44  4C 2B BD      jmp PRG0_loc_BD2B => TARGET PRG0_loc_BD2B"),
    (0xBD47, "\
                    PRG0_loc_BD47:
PRG0:BD47  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:BD4A  38            set c
PRG0:BD4B  E9 0C         sbc a, 12
PRG0:BD4D  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:BD4F  18            clr c
PRG0:BD50  69 17         adc a, 0x17
PRG0:BD52  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:BD54  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BD57  38            set c
PRG0:BD58  E9 0C         sbc a, 12
PRG0:BD5A  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:BD5C  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BD5F  E9 00         sbc a, 0
PRG0:BD61  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:BD63  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BD66  18            clr c
PRG0:BD67  69 0B         adc a, 11
PRG0:BD69  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:BD6B  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BD6E  69 00         adc a, 0
PRG0:BD70  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:BD72  A2 00         li  x, 0"),
    (0xBD74, "\
                    PRG0_loc_BD74:
PRG0:BD74  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BD77  D0 06         bne PRG0_loc_BD7F => TARGET PRG0_loc_BD7F"),
    (0xBD79, "\
                    PRG0_loc_BD79:
PRG0:BD79  E8            inc x
PRG0:BD7A  E4 44         cmp x, [RAM_loc_0044 => READ RAM_loc_0044]
PRG0:BD7C  90 F6         bcc PRG0_loc_BD74 => TARGET PRG0_loc_BD74"),
    (0xBD7E, "\
PRG0:BD7E  60            rts "),
    (0xBD7F, "\
                    PRG0_loc_BD7F:
PRG0:BD7F  C9 51         cmp a, 0x51
PRG0:BD81  90 F6         bcc PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBD83, "\
PRG0:BD83  BD B0 07      ld  a, [RAM_loc_07B0 + x]
PRG0:BD86  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:BD88  90 EF         bcc PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBD8A, "\
PRG0:BD8A  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:BD8C  B0 EB         bcs PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBD8E, "\
PRG0:BD8E  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BD91  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:BD93  90 E4         bcc PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBD95, "\
PRG0:BD95  D0 07         bne PRG0_loc_BD9E => TARGET PRG0_loc_BD9E"),
    (0xBD97, "\
PRG0:BD97  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BD9A  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:BD9C  90 DB         bcc PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBD9E, "\
                    PRG0_loc_BD9E:
PRG0:BD9E  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BDA1  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:BDA3  90 09         bcc PRG0_loc_BDAE => TARGET PRG0_loc_BDAE"),
    (0xBDA5, "\
PRG0:BDA5  D0 D2         bne PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBDA7, "\
PRG0:BDA7  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BDAA  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:BDAC  B0 CB         bcs PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBDAE, "\
                    PRG0_loc_BDAE:
PRG0:BDAE  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BDB1  C9 A8         cmp a, 0xA8
PRG0:BDB3  F0 C4         beq PRG0_loc_BD79 => TARGET PRG0_loc_BD79"),
    (0xBDB5, "\
PRG0:BDB5  A9 01         li  a, 1
PRG0:BDB7  20 70 B9      jsr PRG0_loc_B970 => TARGET PRG0_loc_B970"),
    (0xBDBA, "\
PRG0:BDBA  20 B9 A6      jsr PRG0_loc_A6B9 => TARGET PRG0_loc_A6B9"),
    (0xBDBD, "\
PRG0:BDBD  60            rts "),
    (0xBDBE, "\
                    PRG0_loc_BDBE:
PRG0:BDBE  C9 20         cmp a, 0x20
PRG0:BDC0  90 11         bcc PRG0_loc_BDD3 => TARGET PRG0_loc_BDD3"),
    (0xBDC2, "\
PRG0:BDC2  C9 26         cmp a, 0x26
PRG0:BDC4  B0 0D         bcs PRG0_loc_BDD3 => TARGET PRG0_loc_BDD3"),
    (0xBDC6, "\
PRG0:BDC6  48            psh a
PRG0:BDC7  8A            mov a, x
PRG0:BDC8  48            psh a
PRG0:BDC9  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BDCB  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xBDCE, "\
PRG0:BDCE  68            pul a
PRG0:BDCF  AA            mov x, a
PRG0:BDD0  68            pul a
PRG0:BDD1  38            set c
PRG0:BDD2  60            rts "),
    (0xBDD3, "\
                    PRG0_loc_BDD3:
PRG0:BDD3  C9 2C         cmp a, 0x2C
PRG0:BDD5  90 1A         bcc PRG0_loc_BDF1 => TARGET PRG0_loc_BDF1"),
    (0xBDD7, "\
PRG0:BDD7  C9 35         cmp a, 0x35
PRG0:BDD9  B0 19         bcs PRG0_loc_BDF4 => TARGET PRG0_loc_BDF4"),
    (0xBDDB, "\
PRG0:BDDB  48            psh a
PRG0:BDDC  8A            mov a, x
PRG0:BDDD  48            psh a
PRG0:BDDE  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BDE0  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BDE3  C9 A5         cmp a, 0xA5
PRG0:BDE5  D0 05         bne PRG0_loc_BDEC => TARGET PRG0_loc_BDEC"),
    (0xBDE7, "\
PRG0:BDE7  68            pul a
PRG0:BDE8  AA            mov x, a
PRG0:BDE9  68            pul a
PRG0:BDEA  18            clr c
PRG0:BDEB  60            rts "),
    (0xBDEC, "\
                    PRG0_loc_BDEC:
PRG0:BDEC  68            pul a
PRG0:BDED  AA            mov x, a
PRG0:BDEE  68            pul a
PRG0:BDEF  38            set c
PRG0:BDF0  60            rts "),
    (0xBDF1, "\
                    PRG0_loc_BDF1:
PRG0:BDF1  C9 10         cmp a, 0x10
PRG0:BDF3  60            rts "),
    (0xBDF4, "\
                    PRG0_loc_BDF4:
PRG0:BDF4  48            psh a
PRG0:BDF5  8A            mov a, x
PRG0:BDF6  48            psh a
PRG0:BDF7  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BDF9  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BDFC  C9 A2         cmp a, 0xA2
PRG0:BDFE  D0 EC         bne PRG0_loc_BDEC => TARGET PRG0_loc_BDEC"),
    (0xBE00, "\
PRG0:BE00  68            pul a
PRG0:BE01  AA            mov x, a
PRG0:BE02  68            pul a
PRG0:BE03  18            clr c
PRG0:BE04  60            rts "),
    (0xBE05, "\
                    PRG0_loc_BE05:
PRG0:BE05  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:BE07  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:BE09  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:BE0B  C9 01         cmp a, 1
PRG0:BE0D  B0 0B         bcs PRG0_loc_BE1A => TARGET PRG0_loc_BE1A"),
    (0xBE0F, "\
PRG0:BE0F  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE12, "\
PRG0:BE12  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE15, "\
PRG0:BE15  B0 20         bcs PRG0_loc_BE37 => TARGET PRG0_loc_BE37"),
    (0xBE17, "\
PRG0:BE17  4C 35 BE      jmp PRG0_loc_BE35 => TARGET PRG0_loc_BE35"),
    (0xBE1A, "\
                    PRG0_loc_BE1A:
PRG0:BE1A  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE1D, "\
PRG0:BE1D  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE20, "\
PRG0:BE20  90 0A         bcc PRG0_loc_BE2C => TARGET PRG0_loc_BE2C"),
    (0xBE22, "\
PRG0:BE22  C8            inc y
PRG0:BE23  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE26, "\
PRG0:BE26  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE29, "\
PRG0:BE29  4C 37 BE      jmp PRG0_loc_BE37 => TARGET PRG0_loc_BE37"),
    (0xBE2C, "\
                    PRG0_loc_BE2C:
PRG0:BE2C  C8            inc y
PRG0:BE2D  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE30, "\
PRG0:BE30  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE33, "\
PRG0:BE33  B0 02         bcs PRG0_loc_BE37 => TARGET PRG0_loc_BE37"),
    (0xBE35, "\
                    PRG0_loc_BE35:
PRG0:BE35  18            clr c
PRG0:BE36  60            rts "),
    (0xBE37, "\
                    PRG0_loc_BE37:
PRG0:BE37  38            set c
PRG0:BE38  60            rts "),
    (0xBE39, "\
                    PRG0_loc_BE39:
PRG0:BE39  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:BE3B  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:BE3D  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:BE3F  C9 01         cmp a, 1
PRG0:BE41  B0 0B         bcs PRG0_loc_BE4E => TARGET PRG0_loc_BE4E"),
    (0xBE43, "\
PRG0:BE43  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE46, "\
PRG0:BE46  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE49, "\
PRG0:BE49  B0 20         bcs PRG0_loc_BE6B => TARGET PRG0_loc_BE6B"),
    (0xBE4B, "\
PRG0:BE4B  4C 69 BE      jmp PRG0_loc_BE69 => TARGET PRG0_loc_BE69"),
    (0xBE4E, "\
                    PRG0_loc_BE4E:
PRG0:BE4E  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE51, "\
PRG0:BE51  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE54, "\
PRG0:BE54  90 0A         bcc PRG0_loc_BE60 => TARGET PRG0_loc_BE60"),
    (0xBE56, "\
PRG0:BE56  E8            inc x
PRG0:BE57  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE5A, "\
PRG0:BE5A  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE5D, "\
PRG0:BE5D  4C 6B BE      jmp PRG0_loc_BE6B => TARGET PRG0_loc_BE6B"),
    (0xBE60, "\
                    PRG0_loc_BE60:
PRG0:BE60  E8            inc x
PRG0:BE61  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xBE64, "\
PRG0:BE64  20 BE BD      jsr PRG0_loc_BDBE => TARGET PRG0_loc_BDBE"),
    (0xBE67, "\
PRG0:BE67  B0 02         bcs PRG0_loc_BE6B => TARGET PRG0_loc_BE6B"),
    (0xBE69, "\
                    PRG0_loc_BE69:
PRG0:BE69  18            clr c
PRG0:BE6A  60            rts "),
    (0xBE6B, "\
                    PRG0_loc_BE6B:
PRG0:BE6B  38            set c
PRG0:BE6C  60            rts "),
    (0xBE6D, "\
                    PRG0_loc_BE6D:
PRG0:BE6D  A5 B5         ld  a, [RAM_loc_00B5 => READ RAM_loc_00B5]
PRG0:BE6F  D0 10         bne PRG0_loc_BE81 => TARGET PRG0_loc_BE81"),
    (0xBE71, "\
PRG0:BE71  BD 80 07      ld  a, [RAM_loc_0780 + x]
PRG0:BE74  C9 51         cmp a, 0x51
PRG0:BE76  90 09         bcc PRG0_loc_BE81 => TARGET PRG0_loc_BE81"),
    (0xBE78, "\
PRG0:BE78  C9 87         cmp a, 0x87
PRG0:BE7A  B0 05         bcs PRG0_loc_BE81 => TARGET PRG0_loc_BE81"),
    (0xBE7C, "\
PRG0:BE7C  A9 87         li  a, 0x87
PRG0:BE7E  9D 80 07      st  a, [RAM_loc_0780 + x]"),
    (0xBE81, "\
                    PRG0_loc_BE81:
PRG0:BE81  60            rts "),
    (0xBE82, "\
                    PRG0_loc_BE82:
PRG0:BE82  BD F0 07      ld  a, [RAM_loc_07F0 + x]
PRG0:BE85  29 0F         and a, 15
PRG0:BE87  38            set c
PRG0:BE88  E9 09         sbc a, 9
PRG0:BE8A  85 B5         st  a, [RAM_loc_00B5 => WRITE RAM_loc_00B5]
PRG0:BE8C  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BE8F  BC 90 07      ld  y, [RAM_loc_0790 + x]
PRG0:BE92  D0 03         bne PRG0_loc_BE97 => TARGET PRG0_loc_BE97"),
    (0xBE94, "\
PRG0:BE94  38            set c
PRG0:BE95  E9 01         sbc a, 1"),
    (0xBE97, "\
                    PRG0_loc_BE97:
PRG0:BE97  88            dec y
PRG0:BE98  48            psh a
PRG0:BE99  98            mov a, y
PRG0:BE9A  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BE9D  AA            mov x, a
PRG0:BE9E  68            pul a
PRG0:BE9F  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xBEA2, "\
PRG0:BEA2  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xBEA5, "\
PRG0:BEA5  20 05 BE      jsr PRG0_loc_BE05 => TARGET PRG0_loc_BE05"),
    (0xBEA8, "\
PRG0:BEA8  B0 46         bcs PRG0_loc_BEF0 => TARGET PRG0_loc_BEF0"),
    (0xBEAA, "\
PRG0:BEAA  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BEAC  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BEAF  BC 90 07      ld  y, [RAM_loc_0790 + x]
PRG0:BEB2  D0 03         bne PRG0_loc_BEB7 => TARGET PRG0_loc_BEB7"),
    (0xBEB4, "\
PRG0:BEB4  38            set c
PRG0:BEB5  E9 01         sbc a, 1"),
    (0xBEB7, "\
                    PRG0_loc_BEB7:
PRG0:BEB7  88            dec y
PRG0:BEB8  48            psh a
PRG0:BEB9  98            mov a, y
PRG0:BEBA  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BEBD  AA            mov x, a
PRG0:BEBE  68            pul a
PRG0:BEBF  20 1C C4      jsr PRG0_loc_C41C => TARGET PRG0_loc_C41C"),
    (0xBEC2, "\
PRG0:BEC2  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BEC4  C9 20         cmp a, 0x20
PRG0:BEC6  90 0A         bcc PRG0_loc_BED2 => TARGET PRG0_loc_BED2"),
    (0xBEC8, "\
PRG0:BEC8  C9 26         cmp a, 0x26
PRG0:BECA  B0 24         bcs PRG0_loc_BEF0 => TARGET PRG0_loc_BEF0"),
    (0xBECC, "\
PRG0:BECC  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xBECF, "\
PRG0:BECF  4C F0 BE      jmp PRG0_loc_BEF0 => TARGET PRG0_loc_BEF0"),
    (0xBED2, "\
                    PRG0_loc_BED2:
PRG0:BED2  C9 00         cmp a, 0
PRG0:BED4  D0 1A         bne PRG0_loc_BEF0 => TARGET PRG0_loc_BEF0"),
    (0xBED6, "\
PRG0:BED6  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BED9  D0 03         bne PRG0_loc_BEDE => TARGET PRG0_loc_BEDE"),
    (0xBEDB, "\
PRG0:BEDB  DE A0 07      dec [RAM_loc_07A0 + x]"),
    (0xBEDE, "\
                    PRG0_loc_BEDE:
PRG0:BEDE  DE 90 07      dec [RAM_loc_0790 + x]
PRG0:BEE1  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BEE4  29 F0         and a, 0xF0
PRG0:BEE6  09 09         or  a, 9
PRG0:BEE8  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BEEB  9D F0 07      st  a, [RAM_loc_07F0 + x]
PRG0:BEEE  18            clr c
PRG0:BEEF  60            rts "),
    (0xBEF0, "\
                    PRG0_loc_BEF0:
PRG0:BEF0  38            set c
PRG0:BEF1  60            rts "),
    (0xBEF2, "\
                    PRG0_loc_BEF2:
PRG0:BEF2  BD F0 07      ld  a, [RAM_loc_07F0 + x]
PRG0:BEF5  29 0F         and a, 15
PRG0:BEF7  38            set c
PRG0:BEF8  E9 00         sbc a, 0
PRG0:BEFA  85 B5         st  a, [RAM_loc_00B5 => WRITE RAM_loc_00B5]
PRG0:BEFC  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BEFF  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BF02  48            psh a
PRG0:BF03  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BF06  18            clr c
PRG0:BF07  69 01         adc a, 1
PRG0:BF09  AA            mov x, a
PRG0:BF0A  68            pul a
PRG0:BF0B  69 00         adc a, 0
PRG0:BF0D  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xBF10, "\
PRG0:BF10  48            psh a
PRG0:BF11  8A            mov a, x
PRG0:BF12  18            clr c
PRG0:BF13  69 0F         adc a, 15
PRG0:BF15  AA            mov x, a
PRG0:BF16  68            pul a
PRG0:BF17  69 00         adc a, 0
PRG0:BF19  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xBF1C, "\
PRG0:BF1C  20 05 BE      jsr PRG0_loc_BE05 => TARGET PRG0_loc_BE05"),
    (0xBF1F, "\
PRG0:BF1F  B0 43         bcs PRG0_loc_BF64 => TARGET PRG0_loc_BF64"),
    (0xBF21, "\
PRG0:BF21  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BF23  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BF26  18            clr c
PRG0:BF27  69 01         adc a, 1
PRG0:BF29  A8            mov y, a
PRG0:BF2A  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BF2D  69 00         adc a, 0
PRG0:BF2F  48            psh a
PRG0:BF30  98            mov a, y
PRG0:BF31  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BF34  AA            mov x, a
PRG0:BF35  68            pul a
PRG0:BF36  20 1C C4      jsr PRG0_loc_C41C => TARGET PRG0_loc_C41C"),
    (0xBF39, "\
PRG0:BF39  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BF3B  C9 20         cmp a, 0x20
PRG0:BF3D  90 0A         bcc PRG0_loc_BF49 => TARGET PRG0_loc_BF49"),
    (0xBF3F, "\
PRG0:BF3F  C9 26         cmp a, 0x26
PRG0:BF41  B0 21         bcs PRG0_loc_BF64 => TARGET PRG0_loc_BF64"),
    (0xBF43, "\
PRG0:BF43  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xBF46, "\
PRG0:BF46  4C 64 BF      jmp PRG0_loc_BF64 => TARGET PRG0_loc_BF64"),
    (0xBF49, "\
                    PRG0_loc_BF49:
PRG0:BF49  C9 00         cmp a, 0
PRG0:BF4B  D0 17         bne PRG0_loc_BF64 => TARGET PRG0_loc_BF64"),
    (0xBF4D, "\
PRG0:BF4D  FE 90 07      inc [RAM_loc_0790 + x]
PRG0:BF50  D0 03         bne PRG0_loc_BF55 => TARGET PRG0_loc_BF55"),
    (0xBF52, "\
PRG0:BF52  FE A0 07      inc [RAM_loc_07A0 + x]"),
    (0xBF55, "\
                    PRG0_loc_BF55:
PRG0:BF55  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BF58  29 F0         and a, 0xF0
PRG0:BF5A  09 00         or  a, 0
PRG0:BF5C  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BF5F  9D F0 07      st  a, [RAM_loc_07F0 + x]
PRG0:BF62  18            clr c
PRG0:BF63  60            rts "),
    (0xBF64, "\
                    PRG0_loc_BF64:
PRG0:BF64  38            set c
PRG0:BF65  60            rts "),
    (0xBF66, "\
                    PRG0_loc_BF66:
PRG0:BF66  BD F0 07      ld  a, [RAM_loc_07F0 + x]
PRG0:BF69  29 0F         and a, 15
PRG0:BF6B  38            set c
PRG0:BF6C  E9 03         sbc a, 3
PRG0:BF6E  85 B5         st  a, [RAM_loc_00B5 => WRITE RAM_loc_00B5]
PRG0:BF70  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BF73  88            dec y
PRG0:BF74  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BF77  48            psh a
PRG0:BF78  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BF7B  AA            mov x, a
PRG0:BF7C  68            pul a
PRG0:BF7D  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xBF80, "\
PRG0:BF80  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xBF83, "\
PRG0:BF83  20 39 BE      jsr PRG0_loc_BE39 => TARGET PRG0_loc_BE39"),
    (0xBF86, "\
PRG0:BF86  B0 38         bcs PRG0_loc_BFC0 => TARGET PRG0_loc_BFC0"),
    (0xBF88, "\
PRG0:BF88  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BF8A  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BF8D  88            dec y
PRG0:BF8E  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BF91  48            psh a
PRG0:BF92  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BF95  AA            mov x, a
PRG0:BF96  68            pul a
PRG0:BF97  20 1C C4      jsr PRG0_loc_C41C => TARGET PRG0_loc_C41C"),
    (0xBF9A, "\
PRG0:BF9A  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BF9C  C9 20         cmp a, 0x20
PRG0:BF9E  90 0A         bcc PRG0_loc_BFAA => TARGET PRG0_loc_BFAA"),
    (0xBFA0, "\
PRG0:BFA0  C9 26         cmp a, 0x26
PRG0:BFA2  B0 1C         bcs PRG0_loc_BFC0 => TARGET PRG0_loc_BFC0"),
    (0xBFA4, "\
PRG0:BFA4  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xBFA7, "\
PRG0:BFA7  4C C0 BF      jmp PRG0_loc_BFC0 => TARGET PRG0_loc_BFC0"),
    (0xBFAA, "\
                    PRG0_loc_BFAA:
PRG0:BFAA  C9 00         cmp a, 0
PRG0:BFAC  D0 12         bne PRG0_loc_BFC0 => TARGET PRG0_loc_BFC0"),
    (0xBFAE, "\
PRG0:BFAE  DE B0 07      dec [RAM_loc_07B0 + x]
PRG0:BFB1  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:BFB4  29 F0         and a, 0xF0
PRG0:BFB6  09 03         or  a, 3
PRG0:BFB8  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:BFBB  9D F0 07      st  a, [RAM_loc_07F0 + x]
PRG0:BFBE  18            clr c
PRG0:BFBF  60            rts "),
    (0xBFC0, "\
                    PRG0_loc_BFC0:
PRG0:BFC0  38            set c
PRG0:BFC1  60            rts "),
    (0xBFC2, "\
                    PRG0_loc_BFC2:
PRG0:BFC2  BD F0 07      ld  a, [RAM_loc_07F0 + x]
PRG0:BFC5  29 0F         and a, 15
PRG0:BFC7  38            set c
PRG0:BFC8  E9 06         sbc a, 6
PRG0:BFCA  85 B5         st  a, [RAM_loc_00B5 => WRITE RAM_loc_00B5]
PRG0:BFCC  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BFCF  C8            inc y
PRG0:BFD0  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BFD3  48            psh a
PRG0:BFD4  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BFD7  AA            mov x, a
PRG0:BFD8  68            pul a
PRG0:BFD9  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xBFDC, "\
PRG0:BFDC  48            psh a
PRG0:BFDD  98            mov a, y
PRG0:BFDE  18            clr c
PRG0:BFDF  69 0F         adc a, 15
PRG0:BFE1  A8            mov y, a
PRG0:BFE2  68            pul a
PRG0:BFE3  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xBFE6, "\
PRG0:BFE6  20 39 BE      jsr PRG0_loc_BE39 => TARGET PRG0_loc_BE39"),
    (0xBFE9, "\
PRG0:BFE9  B0 38         bcs PRG0_loc_C023 => TARGET PRG0_loc_C023"),
    (0xBFEB, "\
PRG0:BFEB  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BFED  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:BFF0  C8            inc y
PRG0:BFF1  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:BFF4  48            psh a
PRG0:BFF5  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:BFF8  AA            mov x, a
PRG0:BFF9  68            pul a
PRG0:BFFA  20 1C C4      jsr PRG0_loc_C41C => TARGET PRG0_loc_C41C"),
    (0xBFFD, "\
PRG0:BFFD  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:BFFF  C9 20         cmp a, 0x20
PRG0:C001  90 0A         bcc PRG0_loc_C00D => TARGET PRG0_loc_C00D"),
    (0xC003, "\
PRG0:C003  C9 26         cmp a, 0x26
PRG0:C005  B0 1C         bcs PRG0_loc_C023 => TARGET PRG0_loc_C023"),
    (0xC007, "\
PRG0:C007  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xC00A, "\
PRG0:C00A  4C 23 C0      jmp PRG0_loc_C023 => TARGET PRG0_loc_C023"),
    (0xC00D, "\
                    PRG0_loc_C00D:
PRG0:C00D  C9 00         cmp a, 0
PRG0:C00F  D0 12         bne PRG0_loc_C023 => TARGET PRG0_loc_C023"),
    (0xC011, "\
PRG0:C011  FE B0 07      inc [RAM_loc_07B0 + x]
PRG0:C014  BD C0 07      ld  a, [RAM_loc_07C0 + x]
PRG0:C017  29 F0         and a, 0xF0
PRG0:C019  09 06         or  a, 6
PRG0:C01B  9D C0 07      st  a, [RAM_loc_07C0 + x]
PRG0:C01E  9D F0 07      st  a, [RAM_loc_07F0 + x]
PRG0:C021  18            clr c
PRG0:C022  60            rts "),
    (0xC023, "\
                    PRG0_loc_C023:
PRG0:C023  38            set c
PRG0:C024  60            rts "),
    (0xC025, "\
                    PRG0_loc_C025:
PRG0:C025  A9 00         li  a, 0
PRG0:C027  85 B5         st  a, [RAM_loc_00B5 => WRITE RAM_loc_00B5]
PRG0:C029  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:C02C  BC 90 07      ld  y, [RAM_loc_0790 + x]
PRG0:C02F  D0 03         bne PRG0_loc_C034 => TARGET PRG0_loc_C034"),
    (0xC031, "\
PRG0:C031  38            set c
PRG0:C032  E9 01         sbc a, 1"),
    (0xC034, "\
                    PRG0_loc_C034:
PRG0:C034  88            dec y
PRG0:C035  48            psh a
PRG0:C036  98            mov a, y
PRG0:C037  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:C03A  AA            mov x, a
PRG0:C03B  68            pul a
PRG0:C03C  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xC03F, "\
PRG0:C03F  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC042, "\
PRG0:C042  20 05 BE      jsr PRG0_loc_BE05 => TARGET PRG0_loc_BE05"),
    (0xC045, "\
PRG0:C045  B0 39         bcs PRG0_loc_C080 => TARGET PRG0_loc_C080"),
    (0xC047, "\
PRG0:C047  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:C049  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:C04C  BC 90 07      ld  y, [RAM_loc_0790 + x]
PRG0:C04F  D0 03         bne PRG0_loc_C054 => TARGET PRG0_loc_C054"),
    (0xC051, "\
PRG0:C051  38            set c
PRG0:C052  E9 01         sbc a, 1"),
    (0xC054, "\
                    PRG0_loc_C054:
PRG0:C054  88            dec y
PRG0:C055  48            psh a
PRG0:C056  98            mov a, y
PRG0:C057  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:C05A  AA            mov x, a
PRG0:C05B  68            pul a
PRG0:C05C  20 1C C4      jsr PRG0_loc_C41C => TARGET PRG0_loc_C41C"),
    (0xC05F, "\
PRG0:C05F  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:C061  C9 20         cmp a, 0x20
PRG0:C063  90 0A         bcc PRG0_loc_C06F => TARGET PRG0_loc_C06F"),
    (0xC065, "\
PRG0:C065  C9 26         cmp a, 0x26
PRG0:C067  B0 17         bcs PRG0_loc_C080 => TARGET PRG0_loc_C080"),
    (0xC069, "\
PRG0:C069  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xC06C, "\
PRG0:C06C  4C 80 C0      jmp PRG0_loc_C080 => TARGET PRG0_loc_C080"),
    (0xC06F, "\
                    PRG0_loc_C06F:
PRG0:C06F  C9 00         cmp a, 0
PRG0:C071  D0 0D         bne PRG0_loc_C080 => TARGET PRG0_loc_C080"),
    (0xC073, "\
PRG0:C073  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:C076  D0 03         bne PRG0_loc_C07B => TARGET PRG0_loc_C07B"),
    (0xC078, "\
PRG0:C078  DE A0 07      dec [RAM_loc_07A0 + x]"),
    (0xC07B, "\
                    PRG0_loc_C07B:
PRG0:C07B  DE 90 07      dec [RAM_loc_0790 + x]
PRG0:C07E  18            clr c
PRG0:C07F  60            rts "),
    (0xC080, "\
                    PRG0_loc_C080:
PRG0:C080  38            set c
PRG0:C081  60            rts "),
    (0xC082, "\
                    PRG0_loc_C082:
PRG0:C082  A9 00         li  a, 0
PRG0:C084  85 B5         st  a, [RAM_loc_00B5 => WRITE RAM_loc_00B5]
PRG0:C086  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:C089  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:C08C  48            psh a
PRG0:C08D  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:C090  18            clr c
PRG0:C091  69 01         adc a, 1
PRG0:C093  AA            mov x, a
PRG0:C094  68            pul a
PRG0:C095  69 00         adc a, 0
PRG0:C097  20 08 C3      jsr PRG0_loc_C308 => TARGET PRG0_loc_C308"),
    (0xC09A, "\
PRG0:C09A  48            psh a
PRG0:C09B  8A            mov a, x
PRG0:C09C  18            clr c
PRG0:C09D  69 0F         adc a, 15
PRG0:C09F  AA            mov x, a
PRG0:C0A0  68            pul a
PRG0:C0A1  69 00         adc a, 0
PRG0:C0A3  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC0A6, "\
PRG0:C0A6  20 05 BE      jsr PRG0_loc_BE05 => TARGET PRG0_loc_BE05"),
    (0xC0A9, "\
PRG0:C0A9  B0 36         bcs PRG0_loc_C0E1 => TARGET PRG0_loc_C0E1"),
    (0xC0AB, "\
PRG0:C0AB  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:C0AD  BD 90 07      ld  a, [RAM_loc_0790 + x]
PRG0:C0B0  18            clr c
PRG0:C0B1  69 01         adc a, 1
PRG0:C0B3  A8            mov y, a
PRG0:C0B4  BD A0 07      ld  a, [RAM_loc_07A0 + x]
PRG0:C0B7  69 00         adc a, 0
PRG0:C0B9  48            psh a
PRG0:C0BA  98            mov a, y
PRG0:C0BB  BC B0 07      ld  y, [RAM_loc_07B0 + x]
PRG0:C0BE  AA            mov x, a
PRG0:C0BF  68            pul a
PRG0:C0C0  20 1C C4      jsr PRG0_loc_C41C => TARGET PRG0_loc_C41C"),
    (0xC0C3, "\
PRG0:C0C3  A6 A6         ld  x, [RAM_loc_00A6 => READ RAM_loc_00A6]
PRG0:C0C5  C9 20         cmp a, 0x20
PRG0:C0C7  90 0A         bcc PRG0_loc_C0D3 => TARGET PRG0_loc_C0D3"),
    (0xC0C9, "\
PRG0:C0C9  C9 26         cmp a, 0x26
PRG0:C0CB  B0 14         bcs PRG0_loc_C0E1 => TARGET PRG0_loc_C0E1"),
    (0xC0CD, "\
PRG0:C0CD  20 6D BE      jsr PRG0_loc_BE6D => TARGET PRG0_loc_BE6D"),
    (0xC0D0, "\
PRG0:C0D0  4C E1 C0      jmp PRG0_loc_C0E1 => TARGET PRG0_loc_C0E1"),
    (0xC0D3, "\
                    PRG0_loc_C0D3:
PRG0:C0D3  C9 00         cmp a, 0
PRG0:C0D5  D0 0A         bne PRG0_loc_C0E1 => TARGET PRG0_loc_C0E1"),
    (0xC0D7, "\
PRG0:C0D7  FE 90 07      inc [RAM_loc_0790 + x]
PRG0:C0DA  D0 03         bne PRG0_loc_C0DF => TARGET PRG0_loc_C0DF"),
    (0xC0DC, "\
PRG0:C0DC  FE A0 07      inc [RAM_loc_07A0 + x]"),
    (0xC0DF, "\
                    PRG0_loc_C0DF:
PRG0:C0DF  18            clr c
PRG0:C0E0  60            rts "),
    (0xC0E1, "\
                    PRG0_loc_C0E1:
PRG0:C0E1  38            set c
PRG0:C0E2  60            rts "),
    (0xC0E3, "\
                    PRG0_loc_C0E3:
PRG0:C0E3  A9 FD         li  a, 0xFD
PRG0:C0E5  85 94         st  a, [RAM_loc_0094 => WRITE RAM_loc_0094]
PRG0:C0E7  A9 43         li  a, 0x43
PRG0:C0E9  85 95         st  a, [RAM_loc_0095 => WRITE RAM_loc_0095]
PRG0:C0EB  A9 03         li  a, 3
PRG0:C0ED  85 96         st  a, [RAM_loc_0096 => WRITE RAM_loc_0096]
PRG0:C0EF  60            rts "),
    (0xC0F0, "\
                    PRG0_loc_C0F0:
PRG0:C0F0  A5 94         ld  a, [RAM_loc_0094 => READ RAM_loc_0094]
PRG0:C0F2  18            clr c
PRG0:C0F3  69 C3         adc a, 0xC3
PRG0:C0F5  85 94         st  a, [RAM_loc_0094 => WRITE RAM_loc_0094]
PRG0:C0F7  A5 95         ld  a, [RAM_loc_0095 => READ RAM_loc_0095]
PRG0:C0F9  69 9E         adc a, 0x9E
PRG0:C0FB  85 95         st  a, [RAM_loc_0095 => WRITE RAM_loc_0095]
PRG0:C0FD  A5 96         ld  a, [RAM_loc_0096 => READ RAM_loc_0096]
PRG0:C0FF  69 26         adc a, 0x26
PRG0:C101  85 96         st  a, [RAM_loc_0096 => WRITE RAM_loc_0096]
PRG0:C103  60            rts "),
    (0xC104, "\
                    PRG0_loc_C104:
PRG0:C104  A5 82         ld  a, [RAM_loc_0082 => READ RAM_loc_0082]
PRG0:C106  D0 0A         bne PRG0_loc_C112 => TARGET PRG0_loc_C112"),
    (0xC108, "\
PRG0:C108  A9 01         li  a, 1
PRG0:C10A  85 84         st  a, [RAM_loc_0084 => WRITE RAM_loc_0084]
PRG0:C10C  85 82         st  a, [RAM_loc_0082 => WRITE RAM_loc_0082]
PRG0:C10E  A9 0D         li  a, 13
PRG0:C110  85 85         st  a, [RAM_loc_0085 => WRITE RAM_loc_0085]"),
    (0xC112, "\
                    PRG0_loc_C112:
PRG0:C112  A6 84         ld  x, [RAM_loc_0084 => READ RAM_loc_0084]
PRG0:C114  A4 85         ld  y, [RAM_loc_0085 => READ RAM_loc_0085]
PRG0:C116  A9 11         li  a, 0x11
PRG0:C118  85 86         st  a, [RAM_loc_0086 => WRITE RAM_loc_0086]"),
    (0xC11A, "\
                    PRG0_loc_C11A:
PRG0:C11A  C6 86         dec [RAM_loc_0086 => READ+WRITE RAM_loc_0086]
PRG0:C11C  F0 2A         beq PRG0_loc_C148 => TARGET PRG0_loc_C148"),
    (0xC11E, "\
PRG0:C11E  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC121, "\
PRG0:C121  C9 18         cmp a, 0x18
PRG0:C123  90 12         bcc PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC125, "\
PRG0:C125  C9 23         cmp a, 0x23
PRG0:C127  90 24         bcc PRG0_loc_C14D => TARGET PRG0_loc_C14D"),
    (0xC129, "\
PRG0:C129  C9 34         cmp a, 0x34
PRG0:C12B  D0 03         bne PRG0_loc_C130 => TARGET PRG0_loc_C130"),
    (0xC12D, "\
PRG0:C12D  4C E3 C1      jmp PRG0_loc_C1E3 => TARGET PRG0_loc_C1E3"),
    (0xC130, "\
                    PRG0_loc_C130:
PRG0:C130  C9 3D         cmp a, 0x3D
PRG0:C132  D0 03         bne PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC134, "\
PRG0:C134  4C 20 C2      jmp PRG0_loc_C220 => TARGET PRG0_loc_C220"),
    (0xC137, "\
                    PRG0_loc_C137:
PRG0:C137  E8            inc x
PRG0:C138  E0 1F         cmp x, 0x1F
PRG0:C13A  90 DE         bcc PRG0_loc_C11A => TARGET PRG0_loc_C11A"),
    (0xC13C, "\
PRG0:C13C  A2 01         li  x, 1
PRG0:C13E  88            dec y
PRG0:C13F  C0 03         cmp y, 3
PRG0:C141  B0 D7         bcs PRG0_loc_C11A => TARGET PRG0_loc_C11A"),
    (0xC143, "\
PRG0:C143  A9 00         li  a, 0
PRG0:C145  85 82         st  a, [RAM_loc_0082 => WRITE RAM_loc_0082]"),
    (0xC147, "\
                    PRG0_loc_C147:
PRG0:C147  60            rts "),
    (0xC148, "\
                    PRG0_loc_C148:
PRG0:C148  86 84         st  x, [RAM_loc_0084 => WRITE RAM_loc_0084]
PRG0:C14A  84 85         st  y, [RAM_loc_0085 => WRITE RAM_loc_0085]
PRG0:C14C  60            rts "),
    (0xC14D, "\
                    PRG0_loc_C14D:
PRG0:C14D  48            psh a
PRG0:C14E  C8            inc y
PRG0:C14F  84 0D         st  y, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:C151  A0 00         li  y, 0
PRG0:C153  91 0A         st  a, [[RAM_loc_000A => READ RAM_loc_000A] + y]
PRG0:C155  A4 0D         ld  y, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:C157  A5 B3         ld  a, [RAM_loc_00B3 => READ RAM_loc_00B3]
PRG0:C159  48            psh a
PRG0:C15A  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC15D, "\
PRG0:C15D  B0 2A         bcs PRG0_loc_C189 => TARGET PRG0_loc_C189"),
    (0xC15F, "\
PRG0:C15F  68            pul a
PRG0:C160  30 13         bmi PRG0_loc_C175 => TARGET PRG0_loc_C175"),
    (0xC162, "\
PRG0:C162  20 53 B7      jsr PRG0_loc_B753 => TARGET PRG0_loc_B753"),
    (0xC165, "\
PRG0:C165  88            dec y
PRG0:C166  B0 50         bcs PRG0_loc_C1B8 => TARGET PRG0_loc_C1B8"),
    (0xC168, "\
                    PRG0_loc_C168:
PRG0:C168  A9 06         li  a, 6
PRG0:C16A  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:C16C  68            pul a
PRG0:C16D  20 BB C2      jsr PRG0_loc_C2BB => TARGET PRG0_loc_C2BB"),
    (0xC170, "\
PRG0:C170  B0 D5         bcs PRG0_loc_C147 => TARGET PRG0_loc_C147"),
    (0xC172, "\
PRG0:C172  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC175, "\
                    PRG0_loc_C175:
PRG0:C175  C9 98         cmp a, 0x98
PRG0:C177  D0 0C         bne PRG0_loc_C185 => TARGET PRG0_loc_C185"),
    (0xC179, "\
PRG0:C179  20 53 B7      jsr PRG0_loc_B753 => TARGET PRG0_loc_B753"),
    (0xC17C, "\
PRG0:C17C  88            dec y
PRG0:C17D  C9 00         cmp a, 0
PRG0:C17F  D0 E7         bne PRG0_loc_C168 => TARGET PRG0_loc_C168"),
    (0xC181, "\
PRG0:C181  68            pul a
PRG0:C182  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC185, "\
                    PRG0_loc_C185:
PRG0:C185  88            dec y
PRG0:C186  4C 68 C1      jmp PRG0_loc_C168 => TARGET PRG0_loc_C168"),
    (0xC189, "\
                    PRG0_loc_C189:
PRG0:C189  88            dec y
PRG0:C18A  C9 18         cmp a, 0x18
PRG0:C18C  90 29         bcc PRG0_loc_C1B7 => TARGET PRG0_loc_C1B7"),
    (0xC18E, "\
PRG0:C18E  C9 23         cmp a, 0x23
PRG0:C190  B0 25         bcs PRG0_loc_C1B7 => TARGET PRG0_loc_C1B7"),
    (0xC192, "\
PRG0:C192  68            pul a
PRG0:C193  CA            dec x
PRG0:C194  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC197, "\
PRG0:C197  E8            inc x
PRG0:C198  B0 22         bcs PRG0_loc_C1BC => TARGET PRG0_loc_C1BC"),
    (0xC19A, "\
PRG0:C19A  CA            dec x
PRG0:C19B  C8            inc y
PRG0:C19C  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC19F, "\
PRG0:C19F  E8            inc x
PRG0:C1A0  88            dec y
PRG0:C1A1  B0 19         bcs PRG0_loc_C1BC => TARGET PRG0_loc_C1BC"),
    (0xC1A3, "\
PRG0:C1A3  CA            dec x
PRG0:C1A4  20 47 B8      jsr PRG0_loc_B847 => TARGET PRG0_loc_B847"),
    (0xC1A7, "\
PRG0:C1A7  E8            inc x
PRG0:C1A8  B0 0E         bcs PRG0_loc_C1B8 => TARGET PRG0_loc_C1B8"),
    (0xC1AA, "\
PRG0:C1AA  A9 09         li  a, 9
PRG0:C1AC  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:C1AE  68            pul a
PRG0:C1AF  20 BB C2      jsr PRG0_loc_C2BB => TARGET PRG0_loc_C2BB"),
    (0xC1B2, "\
PRG0:C1B2  B0 2C         bcs PRG0_loc_C1E0 => TARGET PRG0_loc_C1E0"),
    (0xC1B4, "\
PRG0:C1B4  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC1B7, "\
                    PRG0_loc_C1B7:
PRG0:C1B7  68            pul a"),
    (0xC1B8, "\
                    PRG0_loc_C1B8:
PRG0:C1B8  68            pul a
PRG0:C1B9  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC1BC, "\
                    PRG0_loc_C1BC:
PRG0:C1BC  E8            inc x
PRG0:C1BD  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC1C0, "\
PRG0:C1C0  CA            dec x
PRG0:C1C1  B0 F5         bcs PRG0_loc_C1B8 => TARGET PRG0_loc_C1B8"),
    (0xC1C3, "\
PRG0:C1C3  E8            inc x
PRG0:C1C4  C8            inc y
PRG0:C1C5  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC1C8, "\
PRG0:C1C8  CA            dec x
PRG0:C1C9  88            dec y
PRG0:C1CA  B0 EC         bcs PRG0_loc_C1B8 => TARGET PRG0_loc_C1B8"),
    (0xC1CC, "\
PRG0:C1CC  E8            inc x
PRG0:C1CD  20 02 B8      jsr PRG0_loc_B802 => TARGET PRG0_loc_B802"),
    (0xC1D0, "\
PRG0:C1D0  CA            dec x
PRG0:C1D1  B0 E5         bcs PRG0_loc_C1B8 => TARGET PRG0_loc_C1B8"),
    (0xC1D3, "\
PRG0:C1D3  A9 00         li  a, 0
PRG0:C1D5  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:C1D7  68            pul a
PRG0:C1D8  20 BB C2      jsr PRG0_loc_C2BB => TARGET PRG0_loc_C2BB"),
    (0xC1DB, "\
PRG0:C1DB  B0 03         bcs PRG0_loc_C1E0 => TARGET PRG0_loc_C1E0"),
    (0xC1DD, "\
PRG0:C1DD  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC1E0, "\
                    PRG0_loc_C1E0:
PRG0:C1E0  4C 47 C1      jmp PRG0_loc_C147 => TARGET PRG0_loc_C147"),
    (0xC1E3, "\
                    PRG0_loc_C1E3:
PRG0:C1E3  20 F0 C0      jsr PRG0_loc_C0F0 => TARGET PRG0_loc_C0F0"),
    (0xC1E6, "\
PRG0:C1E6  C9 04         cmp a, 4
PRG0:C1E8  B0 33         bcs PRG0_loc_C21D => TARGET PRG0_loc_C21D"),
    (0xC1EA, "\
PRG0:C1EA  A5 95         ld  a, [RAM_loc_0095 => READ RAM_loc_0095]
PRG0:C1EC  C9 80         cmp a, 0x80
PRG0:C1EE  90 18         bcc PRG0_loc_C208 => TARGET PRG0_loc_C208"),
    (0xC1F0, "\
PRG0:C1F0  C9 C0         cmp a, 0xC0
PRG0:C1F2  90 0A         bcc PRG0_loc_C1FE => TARGET PRG0_loc_C1FE"),
    (0xC1F4, "\
PRG0:C1F4  E8            inc x
PRG0:C1F5  A9 37         li  a, 0x37
PRG0:C1F7  20 5D C2      jsr PRG0_loc_C25D => TARGET PRG0_loc_C25D"),
    (0xC1FA, "\
PRG0:C1FA  CA            dec x
PRG0:C1FB  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC1FE, "\
                    PRG0_loc_C1FE:
PRG0:C1FE  CA            dec x
PRG0:C1FF  A9 31         li  a, 0x31
PRG0:C201  20 5D C2      jsr PRG0_loc_C25D => TARGET PRG0_loc_C25D"),
    (0xC204, "\
PRG0:C204  E8            inc x
PRG0:C205  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC208, "\
                    PRG0_loc_C208:
PRG0:C208  C9 40         cmp a, 0x40
PRG0:C20A  90 0A         bcc PRG0_loc_C216 => TARGET PRG0_loc_C216"),
    (0xC20C, "\
PRG0:C20C  C8            inc y
PRG0:C20D  A9 43         li  a, 0x43
PRG0:C20F  20 5D C2      jsr PRG0_loc_C25D => TARGET PRG0_loc_C25D"),
    (0xC212, "\
PRG0:C212  88            dec y
PRG0:C213  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC216, "\
                    PRG0_loc_C216:
PRG0:C216  88            dec y
PRG0:C217  A9 3D         li  a, 0x3D
PRG0:C219  20 5D C2      jsr PRG0_loc_C25D => TARGET PRG0_loc_C25D"),
    (0xC21C, "\
PRG0:C21C  C8            inc y"),
    (0xC21D, "\
                    PRG0_loc_C21D:
PRG0:C21D  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC220, "\
                    PRG0_loc_C220:
PRG0:C220  20 F0 C0      jsr PRG0_loc_C0F0 => TARGET PRG0_loc_C0F0"),
    (0xC223, "\
PRG0:C223  C9 05         cmp a, 5
PRG0:C225  B0 33         bcs PRG0_loc_C25A => TARGET PRG0_loc_C25A"),
    (0xC227, "\
PRG0:C227  A5 95         ld  a, [RAM_loc_0095 => READ RAM_loc_0095]
PRG0:C229  C9 80         cmp a, 0x80
PRG0:C22B  90 18         bcc PRG0_loc_C245 => TARGET PRG0_loc_C245"),
    (0xC22D, "\
PRG0:C22D  C9 C0         cmp a, 0xC0
PRG0:C22F  90 0A         bcc PRG0_loc_C23B => TARGET PRG0_loc_C23B"),
    (0xC231, "\
PRG0:C231  E8            inc x
PRG0:C232  A9 4F         li  a, 0x4F
PRG0:C234  20 80 C2      jsr PRG0_loc_C280 => TARGET PRG0_loc_C280"),
    (0xC237, "\
PRG0:C237  CA            dec x
PRG0:C238  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC23B, "\
                    PRG0_loc_C23B:
PRG0:C23B  CA            dec x
PRG0:C23C  A9 49         li  a, 0x49
PRG0:C23E  20 80 C2      jsr PRG0_loc_C280 => TARGET PRG0_loc_C280"),
    (0xC241, "\
PRG0:C241  E8            inc x
PRG0:C242  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC245, "\
                    PRG0_loc_C245:
PRG0:C245  C9 40         cmp a, 0x40
PRG0:C247  90 0A         bcc PRG0_loc_C253 => TARGET PRG0_loc_C253"),
    (0xC249, "\
PRG0:C249  C8            inc y
PRG0:C24A  A9 5B         li  a, 0x5B
PRG0:C24C  20 80 C2      jsr PRG0_loc_C280 => TARGET PRG0_loc_C280"),
    (0xC24F, "\
PRG0:C24F  88            dec y
PRG0:C250  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC253, "\
                    PRG0_loc_C253:
PRG0:C253  88            dec y
PRG0:C254  A9 55         li  a, 0x55
PRG0:C256  20 80 C2      jsr PRG0_loc_C280 => TARGET PRG0_loc_C280"),
    (0xC259, "\
PRG0:C259  C8            inc y"),
    (0xC25A, "\
                    PRG0_loc_C25A:
PRG0:C25A  4C 37 C1      jmp PRG0_loc_C137 => TARGET PRG0_loc_C137"),
    (0xC25D, "\
                    PRG0_loc_C25D:
PRG0:C25D  48            psh a
PRG0:C25E  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC261, "\
PRG0:C261  C9 10         cmp a, 0x10
PRG0:C263  B0 05         bcs PRG0_loc_C26A => TARGET PRG0_loc_C26A"),
    (0xC265, "\
                    PRG0_loc_C265:
PRG0:C265  68            pul a
PRG0:C266  20 5F B2      jsr PRG0_loc_B25F => TARGET PRG0_loc_B25F"),
    (0xC269, "\
PRG0:C269  60            rts "),
    (0xC26A, "\
                    PRG0_loc_C26A:
PRG0:C26A  C9 28         cmp a, 0x28
PRG0:C26C  90 10         bcc PRG0_loc_C27E => TARGET PRG0_loc_C27E"),
    (0xC26E, "\
PRG0:C26E  C9 2C         cmp a, 0x2C
PRG0:C270  90 F3         bcc PRG0_loc_C265 => TARGET PRG0_loc_C265"),
    (0xC272, "\
PRG0:C272  C9 3D         cmp a, 0x3D
PRG0:C274  D0 08         bne PRG0_loc_C27E => TARGET PRG0_loc_C27E"),
    (0xC276, "\
PRG0:C276  68            pul a
PRG0:C277  18            clr c
PRG0:C278  69 30         adc a, 0x30
PRG0:C27A  20 5F B2      jsr PRG0_loc_B25F => TARGET PRG0_loc_B25F"),
    (0xC27D, "\
PRG0:C27D  60            rts "),
    (0xC27E, "\
                    PRG0_loc_C27E:
PRG0:C27E  68            pul a
PRG0:C27F  60            rts "),
    (0xC280, "\
                    PRG0_loc_C280:
PRG0:C280  48            psh a
PRG0:C281  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC284, "\
PRG0:C284  C9 10         cmp a, 0x10
PRG0:C286  B0 0F         bcs PRG0_loc_C297 => TARGET PRG0_loc_C297"),
    (0xC288, "\
                    PRG0_loc_C288:
PRG0:C288  68            pul a
PRG0:C289  20 5F B2      jsr PRG0_loc_B25F => TARGET PRG0_loc_B25F"),
    (0xC28C, "\
PRG0:C28C  60            rts "),
    (0xC28D, "\
                    PRG0_loc_C28D:
PRG0:C28D  20 2A AF      jsr PRG0_loc_AF2A => TARGET PRG0_loc_AF2A"),
    (0xC290, "\
                    PRG0_loc_C290:
PRG0:C290  A9 06         li  a, 6
PRG0:C292  20 05 AF      jsr PRG0_loc_AF05 => TARGET PRG0_loc_AF05"),
    (0xC295, "\
PRG0:C295  68            pul a
PRG0:C296  60            rts "),
    (0xC297, "\
                    PRG0_loc_C297:
PRG0:C297  C9 18         cmp a, 0x18
PRG0:C299  90 1E         bcc PRG0_loc_C2B9 => TARGET PRG0_loc_C2B9"),
    (0xC29B, "\
PRG0:C29B  C9 1C         cmp a, 0x1C
PRG0:C29D  90 E9         bcc PRG0_loc_C288 => TARGET PRG0_loc_C288"),
    (0xC29F, "\
PRG0:C29F  C9 1E         cmp a, 0x1E
PRG0:C2A1  F0 ED         beq PRG0_loc_C290 => TARGET PRG0_loc_C290"),
    (0xC2A3, "\
PRG0:C2A3  C9 27         cmp a, 0x27
PRG0:C2A5  F0 E6         beq PRG0_loc_C28D => TARGET PRG0_loc_C28D"),
    (0xC2A7, "\
PRG0:C2A7  90 10         bcc PRG0_loc_C2B9 => TARGET PRG0_loc_C2B9"),
    (0xC2A9, "\
PRG0:C2A9  C9 2C         cmp a, 0x2C
PRG0:C2AB  90 DB         bcc PRG0_loc_C288 => TARGET PRG0_loc_C288"),
    (0xC2AD, "\
PRG0:C2AD  C9 34         cmp a, 0x34
PRG0:C2AF  D0 08         bne PRG0_loc_C2B9 => TARGET PRG0_loc_C2B9"),
    (0xC2B1, "\
PRG0:C2B1  68            pul a
PRG0:C2B2  18            clr c
PRG0:C2B3  69 30         adc a, 0x30
PRG0:C2B5  20 5F B2      jsr PRG0_loc_B25F => TARGET PRG0_loc_B25F"),
    (0xC2B8, "\
PRG0:C2B8  60            rts "),
    (0xC2B9, "\
                    PRG0_loc_C2B9:
PRG0:C2B9  68            pul a
PRG0:C2BA  60            rts "),
    (0xC2BB, "\
                    PRG0_loc_C2BB:
PRG0:C2BB  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:C2BD  8A            mov a, x
PRG0:C2BE  48            psh a
PRG0:C2BF  A2 00         li  x, 0"),
    (0xC2C1, "\
                    PRG0_loc_C2C1:
PRG0:C2C1  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:C2C4  F0 09         beq PRG0_loc_C2CF => TARGET PRG0_loc_C2CF"),
    (0xC2C6, "\
PRG0:C2C6  E8            inc x
PRG0:C2C7  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:C2C9  90 F6         bcc PRG0_loc_C2C1 => TARGET PRG0_loc_C2C1"),
    (0xC2CB, "\
PRG0:C2CB  68            pul a
PRG0:C2CC  AA            mov x, a
PRG0:C2CD  38            set c
PRG0:C2CE  60            rts "),
    (0xC2CF, "\
                    PRG0_loc_C2CF:
PRG0:C2CF  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C2D1  9D 60 06      st  a, [RAM_loc_0660 + x]
PRG0:C2D4  68            pul a
PRG0:C2D5  48            psh a
PRG0:C2D6  0A            shl a
PRG0:C2D7  0A            shl a
PRG0:C2D8  0A            shl a
PRG0:C2D9  0A            shl a
PRG0:C2DA  9D 7B 06      st  a, [RAM_loc_067B + x]
PRG0:C2DD  A9 00         li  a, 0
PRG0:C2DF  2A            rol a
PRG0:C2E0  9D 96 06      st  a, [RAM_loc_0696 + x]
PRG0:C2E3  98            mov a, y
PRG0:C2E4  0A            shl a
PRG0:C2E5  0A            shl a
PRG0:C2E6  0A            shl a
PRG0:C2E7  0A            shl a
PRG0:C2E8  9D B1 06      st  a, [RAM_loc_06B1 + x]
PRG0:C2EB  A5 0D         ld  a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:C2ED  9D CC 06      st  a, [RAM_loc_06CC + x]
PRG0:C2F0  A9 10         li  a, 0x10
PRG0:C2F2  9D E7 06      st  a, [RAM_loc_06E7 + x]
PRG0:C2F5  98            mov a, y
PRG0:C2F6  9D 1D 07      st  a, [RAM_loc_071D + x]
PRG0:C2F9  68            pul a
PRG0:C2FA  9D 02 07      st  a, [RAM_loc_0702 + x]
PRG0:C2FD  AA            mov x, a
PRG0:C2FE  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC301, "\
PRG0:C301  A9 00         li  a, 0
PRG0:C303  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xC306, "\
PRG0:C306  18            clr c
PRG0:C307  60            rts "),
    (0xC308, "\
                    PRG0_loc_C308:
PRG0:C308  48            psh a
PRG0:C309  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:C30B  A5 49         ld  a, [RAM_loc_0049 => READ RAM_loc_0049]
PRG0:C30D  F0 03         beq PRG0_loc_C312 => TARGET PRG0_loc_C312"),
    (0xC30F, "\
PRG0:C30F  4C 66 C3      jmp PRG0_loc_C366 => TARGET PRG0_loc_C366"),
    (0xC312, "\
                    PRG0_loc_C312:
PRG0:C312  98            mov a, y
PRG0:C313  48            psh a
PRG0:C314  38            set c
PRG0:C315  E9 0C         sbc a, 12
PRG0:C317  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:C319  18            clr c
PRG0:C31A  69 17         adc a, 0x17
PRG0:C31C  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:C31E  8A            mov a, x
PRG0:C31F  48            psh a
PRG0:C320  38            set c
PRG0:C321  E9 0C         sbc a, 12
PRG0:C323  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:C325  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C327  E9 00         sbc a, 0
PRG0:C329  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:C32B  8A            mov a, x
PRG0:C32C  18            clr c
PRG0:C32D  69 0B         adc a, 11
PRG0:C32F  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:C331  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C333  69 00         adc a, 0
PRG0:C335  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:C337  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C339  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:C33B  90 25         bcc PRG0_loc_C362 => TARGET PRG0_loc_C362"),
    (0xC33D, "\
PRG0:C33D  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:C33F  B0 21         bcs PRG0_loc_C362 => TARGET PRG0_loc_C362"),
    (0xC341, "\
PRG0:C341  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C343  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:C345  90 1B         bcc PRG0_loc_C362 => TARGET PRG0_loc_C362"),
    (0xC347, "\
PRG0:C347  D0 06         bne PRG0_loc_C34F => TARGET PRG0_loc_C34F"),
    (0xC349, "\
PRG0:C349  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C34B  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:C34D  90 13         bcc PRG0_loc_C362 => TARGET PRG0_loc_C362"),
    (0xC34F, "\
                    PRG0_loc_C34F:
PRG0:C34F  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C351  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:C353  90 08         bcc PRG0_loc_C35D => TARGET PRG0_loc_C35D"),
    (0xC355, "\
PRG0:C355  D0 0B         bne PRG0_loc_C362 => TARGET PRG0_loc_C362"),
    (0xC357, "\
PRG0:C357  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C359  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:C35B  B0 05         bcs PRG0_loc_C362 => TARGET PRG0_loc_C362"),
    (0xC35D, "\
                    PRG0_loc_C35D:
PRG0:C35D  A9 00         li  a, 0
PRG0:C35F  20 16 A8      jsr PRG0_loc_A816 => TARGET PRG0_loc_A816"),
    (0xC362, "\
                    PRG0_loc_C362:
PRG0:C362  68            pul a
PRG0:C363  AA            mov x, a
PRG0:C364  68            pul a
PRG0:C365  A8            mov y, a"),
    (0xC366, "\
                    PRG0_loc_C366:
PRG0:C366  68            pul a
PRG0:C367  60            rts "),
    (0xC368, "\
                    PRG0_loc_C368:
PRG0:C368  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:C36A  98            mov a, y
PRG0:C36B  38            set c
PRG0:C36C  E9 0F         sbc a, 15
PRG0:C36E  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:C370  18            clr c
PRG0:C371  69 1F         adc a, 0x1F
PRG0:C373  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:C375  8A            mov a, x
PRG0:C376  38            set c
PRG0:C377  E9 0F         sbc a, 15
PRG0:C379  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:C37B  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C37D  E9 00         sbc a, 0
PRG0:C37F  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:C381  8A            mov a, x
PRG0:C382  18            clr c
PRG0:C383  69 10         adc a, 0x10
PRG0:C385  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:C387  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C389  69 00         adc a, 0
PRG0:C38B  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:C38D  98            mov a, y
PRG0:C38E  38            set c
PRG0:C38F  E9 0B         sbc a, 11
PRG0:C391  85 AD         st  a, [RAM_loc_00AD => WRITE RAM_loc_00AD]
PRG0:C393  18            clr c
PRG0:C394  69 17         adc a, 0x17
PRG0:C396  85 AE         st  a, [RAM_loc_00AE => WRITE RAM_loc_00AE]
PRG0:C398  8A            mov a, x
PRG0:C399  38            set c
PRG0:C39A  E9 0B         sbc a, 11
PRG0:C39C  85 AF         st  a, [RAM_loc_00AF => WRITE RAM_loc_00AF]
PRG0:C39E  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C3A0  E9 00         sbc a, 0
PRG0:C3A2  85 B0         st  a, [RAM_loc_00B0 => WRITE RAM_loc_00B0]
PRG0:C3A4  8A            mov a, x
PRG0:C3A5  18            clr c
PRG0:C3A6  69 0C         adc a, 12
PRG0:C3A8  85 B1         st  a, [RAM_loc_00B1 => WRITE RAM_loc_00B1]
PRG0:C3AA  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C3AC  69 00         adc a, 0
PRG0:C3AE  85 B2         st  a, [RAM_loc_00B2 => WRITE RAM_loc_00B2]
PRG0:C3B0  A2 00         li  x, 0"),
    (0xC3B2, "\
                    PRG0_loc_C3B2:
PRG0:C3B2  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:C3B5  F0 2B         beq PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC3B7, "\
PRG0:C3B7  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:C3BA  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:C3BC  90 24         bcc PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC3BE, "\
PRG0:C3BE  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:C3C0  B0 20         bcs PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC3C2, "\
PRG0:C3C2  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:C3C5  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:C3C7  90 19         bcc PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC3C9, "\
PRG0:C3C9  D0 07         bne PRG0_loc_C3D2 => TARGET PRG0_loc_C3D2"),
    (0xC3CB, "\
PRG0:C3CB  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:C3CE  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:C3D0  90 10         bcc PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC3D2, "\
                    PRG0_loc_C3D2:
PRG0:C3D2  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:C3D5  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:C3D7  90 11         bcc PRG0_loc_C3EA => TARGET PRG0_loc_C3EA"),
    (0xC3D9, "\
PRG0:C3D9  D0 07         bne PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC3DB, "\
PRG0:C3DB  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:C3DE  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:C3E0  90 08         bcc PRG0_loc_C3EA => TARGET PRG0_loc_C3EA"),
    (0xC3E2, "\
                    PRG0_loc_C3E2:
PRG0:C3E2  E8            inc x
PRG0:C3E3  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:C3E5  90 CB         bcc PRG0_loc_C3B2 => TARGET PRG0_loc_C3B2"),
    (0xC3E7, "\
PRG0:C3E7  A9 00         li  a, 0
PRG0:C3E9  60            rts "),
    (0xC3EA, "\
                    PRG0_loc_C3EA:
PRG0:C3EA  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:C3ED  C5 AD         cmp a, [RAM_loc_00AD => READ RAM_loc_00AD]
PRG0:C3EF  90 08         bcc PRG0_loc_C3F9 => TARGET PRG0_loc_C3F9"),
    (0xC3F1, "\
PRG0:C3F1  C5 AE         cmp a, [RAM_loc_00AE => READ RAM_loc_00AE]
PRG0:C3F3  B0 04         bcs PRG0_loc_C3F9 => TARGET PRG0_loc_C3F9"),
    (0xC3F5, "\
                    PRG0_loc_C3F5:
PRG0:C3F5  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:C3F8  60            rts "),
    (0xC3F9, "\
                    PRG0_loc_C3F9:
PRG0:C3F9  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:C3FC  C5 B0         cmp a, [RAM_loc_00B0 => READ RAM_loc_00B0]
PRG0:C3FE  90 E2         bcc PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC400, "\
PRG0:C400  D0 07         bne PRG0_loc_C409 => TARGET PRG0_loc_C409"),
    (0xC402, "\
PRG0:C402  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:C405  C5 AF         cmp a, [RAM_loc_00AF => READ RAM_loc_00AF]
PRG0:C407  90 D9         bcc PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC409, "\
                    PRG0_loc_C409:
PRG0:C409  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:C40C  C5 B2         cmp a, [RAM_loc_00B2 => READ RAM_loc_00B2]
PRG0:C40E  90 E5         bcc PRG0_loc_C3F5 => TARGET PRG0_loc_C3F5"),
    (0xC410, "\
PRG0:C410  D0 D0         bne PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC412, "\
PRG0:C412  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:C415  C5 B1         cmp a, [RAM_loc_00B1 => READ RAM_loc_00B1]
PRG0:C417  90 DC         bcc PRG0_loc_C3F5 => TARGET PRG0_loc_C3F5"),
    (0xC419, "\
PRG0:C419  4C E2 C3      jmp PRG0_loc_C3E2 => TARGET PRG0_loc_C3E2"),
    (0xC41C, "\
                    PRG0_loc_C41C:
PRG0:C41C  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:C41E  98            mov a, y
PRG0:C41F  38            set c
PRG0:C420  E9 0F         sbc a, 15
PRG0:C422  85 A7         st  a, [RAM_loc_00A7 => WRITE RAM_loc_00A7]
PRG0:C424  18            clr c
PRG0:C425  69 1F         adc a, 0x1F
PRG0:C427  85 A8         st  a, [RAM_loc_00A8 => WRITE RAM_loc_00A8]
PRG0:C429  8A            mov a, x
PRG0:C42A  38            set c
PRG0:C42B  E9 0F         sbc a, 15
PRG0:C42D  85 A9         st  a, [RAM_loc_00A9 => WRITE RAM_loc_00A9]
PRG0:C42F  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C431  E9 00         sbc a, 0
PRG0:C433  85 AA         st  a, [RAM_loc_00AA => WRITE RAM_loc_00AA]
PRG0:C435  8A            mov a, x
PRG0:C436  18            clr c
PRG0:C437  69 10         adc a, 0x10
PRG0:C439  85 AB         st  a, [RAM_loc_00AB => WRITE RAM_loc_00AB]
PRG0:C43B  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C43D  69 00         adc a, 0
PRG0:C43F  85 AC         st  a, [RAM_loc_00AC => WRITE RAM_loc_00AC]
PRG0:C441  A2 00         li  x, 0"),
    (0xC443, "\
                    PRG0_loc_C443:
PRG0:C443  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:C446  F0 2B         beq PRG0_loc_C473 => TARGET PRG0_loc_C473"),
    (0xC448, "\
PRG0:C448  BD B1 06      ld  a, [RAM_loc_06B1 + x]
PRG0:C44B  C5 A7         cmp a, [RAM_loc_00A7 => READ RAM_loc_00A7]
PRG0:C44D  90 24         bcc PRG0_loc_C473 => TARGET PRG0_loc_C473"),
    (0xC44F, "\
PRG0:C44F  C5 A8         cmp a, [RAM_loc_00A8 => READ RAM_loc_00A8]
PRG0:C451  B0 20         bcs PRG0_loc_C473 => TARGET PRG0_loc_C473"),
    (0xC453, "\
PRG0:C453  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:C456  C5 AA         cmp a, [RAM_loc_00AA => READ RAM_loc_00AA]
PRG0:C458  90 19         bcc PRG0_loc_C473 => TARGET PRG0_loc_C473"),
    (0xC45A, "\
PRG0:C45A  D0 07         bne PRG0_loc_C463 => TARGET PRG0_loc_C463"),
    (0xC45C, "\
PRG0:C45C  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:C45F  C5 A9         cmp a, [RAM_loc_00A9 => READ RAM_loc_00A9]
PRG0:C461  90 10         bcc PRG0_loc_C473 => TARGET PRG0_loc_C473"),
    (0xC463, "\
                    PRG0_loc_C463:
PRG0:C463  BD 96 06      ld  a, [RAM_loc_0696 + x]
PRG0:C466  C5 AC         cmp a, [RAM_loc_00AC => READ RAM_loc_00AC]
PRG0:C468  90 11         bcc PRG0_loc_C47B => TARGET PRG0_loc_C47B"),
    (0xC46A, "\
PRG0:C46A  D0 07         bne PRG0_loc_C473 => TARGET PRG0_loc_C473"),
    (0xC46C, "\
PRG0:C46C  BD 7B 06      ld  a, [RAM_loc_067B + x]
PRG0:C46F  C5 AB         cmp a, [RAM_loc_00AB => READ RAM_loc_00AB]
PRG0:C471  90 08         bcc PRG0_loc_C47B => TARGET PRG0_loc_C47B"),
    (0xC473, "\
                    PRG0_loc_C473:
PRG0:C473  E8            inc x
PRG0:C474  E4 83         cmp x, [RAM_loc_0083 => READ RAM_loc_0083]
PRG0:C476  90 CB         bcc PRG0_loc_C443 => TARGET PRG0_loc_C443"),
    (0xC478, "\
PRG0:C478  A9 00         li  a, 0
PRG0:C47A  60            rts "),
    (0xC47B, "\
                    PRG0_loc_C47B:
PRG0:C47B  BD 60 06      ld  a, [RAM_loc_0660 + x]
PRG0:C47E  60            rts "),
    (0xC47F, "\
                    PRG0_loc_C47F:
PRG0:C47F  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C481  D0 07         bne PRG0_loc_C48A => TARGET PRG0_loc_C48A"),
    (0xC483, "\
PRG0:C483  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C485  D0 03         bne PRG0_loc_C48A => TARGET PRG0_loc_C48A"),
    (0xC487, "\
PRG0:C487  4C D0 C4      jmp PRG0_loc_C4D0 => TARGET PRG0_loc_C4D0"),
    (0xC48A, "\
                    PRG0_loc_C48A:
PRG0:C48A  A4 53         ld  y, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C48C  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C48E  D0 01         bne PRG0_loc_C491 => TARGET PRG0_loc_C491"),
    (0xC490, "\
PRG0:C490  88            dec y"),
    (0xC491, "\
                    PRG0_loc_C491:
PRG0:C491  CA            dec x
PRG0:C492  98            mov a, y
PRG0:C493  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C495  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC498, "\
PRG0:C498  A9 09         li  a, 9
PRG0:C49A  85 87         st  a, [RAM_loc_0087 => WRITE RAM_loc_0087]
PRG0:C49C  85 B6         st  a, [RAM_loc_00B6 => WRITE RAM_loc_00B6]
PRG0:C49E  20 5C C9      jsr PRG0_loc_C95C => TARGET PRG0_loc_C95C"),
    (0xC4A1, "\
PRG0:C4A1  B0 2D         bcs PRG0_loc_C4D0 => TARGET PRG0_loc_C4D0"),
    (0xC4A3, "\
PRG0:C4A3  A4 53         ld  y, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C4A5  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C4A7  D0 01         bne PRG0_loc_C4AA => TARGET PRG0_loc_C4AA"),
    (0xC4A9, "\
PRG0:C4A9  88            dec y"),
    (0xC4AA, "\
                    PRG0_loc_C4AA:
PRG0:C4AA  CA            dec x
PRG0:C4AB  98            mov a, y
PRG0:C4AC  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C4AE  20 68 C3      jsr PRG0_loc_C368 => TARGET PRG0_loc_C368"),
    (0xC4B1, "\
PRG0:C4B1  C9 20         cmp a, 0x20
PRG0:C4B3  90 0A         bcc PRG0_loc_C4BF => TARGET PRG0_loc_C4BF"),
    (0xC4B5, "\
PRG0:C4B5  C9 26         cmp a, 0x26
PRG0:C4B7  B0 17         bcs PRG0_loc_C4D0 => TARGET PRG0_loc_C4D0"),
    (0xC4B9, "\
PRG0:C4B9  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xC4BC, "\
PRG0:C4BC  4C D0 C4      jmp PRG0_loc_C4D0 => TARGET PRG0_loc_C4D0"),
    (0xC4BF, "\
                    PRG0_loc_C4BF:
PRG0:C4BF  C9 00         cmp a, 0
PRG0:C4C1  D0 0D         bne PRG0_loc_C4D0 => TARGET PRG0_loc_C4D0"),
    (0xC4C3, "\
PRG0:C4C3  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C4C5  D0 02         bne PRG0_loc_C4C9 => TARGET PRG0_loc_C4C9"),
    (0xC4C7, "\
PRG0:C4C7  C6 53         dec [RAM_loc_0053 => READ+WRITE RAM_loc_0053]"),
    (0xC4C9, "\
                    PRG0_loc_C4C9:
PRG0:C4C9  C6 52         dec [RAM_loc_0052 => READ+WRITE RAM_loc_0052]
PRG0:C4CB  E6 4D         inc [RAM_loc_004D => READ+WRITE RAM_loc_004D]
PRG0:C4CD  4C D9 C4      jmp PRG0_loc_C4D9 => TARGET PRG0_loc_C4D9"),
    (0xC4D0, "\
                    PRG0_loc_C4D0:
PRG0:C4D0  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:C4D2  29 0C         and a, 12
PRG0:C4D4  F0 03         beq PRG0_loc_C4D9 => TARGET PRG0_loc_C4D9"),
    (0xC4D6, "\
PRG0:C4D6  4C 57 C5      jmp PRG0_loc_C557 => TARGET PRG0_loc_C557"),
    (0xC4D9, "\
                    PRG0_loc_C4D9:
PRG0:C4D9  A5 BF         ld  a, [RAM_loc_00BF => READ RAM_loc_00BF]
PRG0:C4DB  C9 09         cmp a, 9
PRG0:C4DD  F0 04         beq PRG0_loc_C4E3 => TARGET PRG0_loc_C4E3"),
    (0xC4DF, "\
PRG0:C4DF  A9 00         li  a, 0
PRG0:C4E1  85 C0         st  a, [RAM_loc_00C0 => WRITE RAM_loc_00C0]"),
    (0xC4E3, "\
                    PRG0_loc_C4E3:
PRG0:C4E3  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:C4E5  09 40         or  a, 0x40
PRG0:C4E7  4C 51 C5      jmp PRG0_loc_C551 => TARGET PRG0_loc_C551"),
    (0xC4EA, "\
                    PRG0_loc_C4EA:
PRG0:C4EA  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C4EC  F0 09         beq PRG0_loc_C4F7 => TARGET PRG0_loc_C4F7"),
    (0xC4EE, "\
PRG0:C4EE  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C4F0  C9 F0         cmp a, 0xF0
PRG0:C4F2  90 03         bcc PRG0_loc_C4F7 => TARGET PRG0_loc_C4F7"),
    (0xC4F4, "\
PRG0:C4F4  4C 3D C5      jmp PRG0_loc_C53D => TARGET PRG0_loc_C53D"),
    (0xC4F7, "\
                    PRG0_loc_C4F7:
PRG0:C4F7  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C4F9  18            clr c
PRG0:C4FA  69 10         adc a, 0x10
PRG0:C4FC  AA            mov x, a
PRG0:C4FD  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C4FF  69 00         adc a, 0
PRG0:C501  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C503  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC506, "\
PRG0:C506  A9 00         li  a, 0
PRG0:C508  85 87         st  a, [RAM_loc_0087 => WRITE RAM_loc_0087]
PRG0:C50A  85 B6         st  a, [RAM_loc_00B6 => WRITE RAM_loc_00B6]
PRG0:C50C  20 5C C9      jsr PRG0_loc_C95C => TARGET PRG0_loc_C95C"),
    (0xC50F, "\
PRG0:C50F  B0 2C         bcs PRG0_loc_C53D => TARGET PRG0_loc_C53D"),
    (0xC511, "\
PRG0:C511  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C513  18            clr c
PRG0:C514  69 01         adc a, 1
PRG0:C516  AA            mov x, a
PRG0:C517  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C519  69 00         adc a, 0
PRG0:C51B  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C51D  20 68 C3      jsr PRG0_loc_C368 => TARGET PRG0_loc_C368"),
    (0xC520, "\
PRG0:C520  C9 20         cmp a, 0x20
PRG0:C522  90 0A         bcc PRG0_loc_C52E => TARGET PRG0_loc_C52E"),
    (0xC524, "\
PRG0:C524  C9 26         cmp a, 0x26
PRG0:C526  B0 15         bcs PRG0_loc_C53D => TARGET PRG0_loc_C53D"),
    (0xC528, "\
PRG0:C528  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xC52B, "\
PRG0:C52B  4C 3D C5      jmp PRG0_loc_C53D => TARGET PRG0_loc_C53D"),
    (0xC52E, "\
                    PRG0_loc_C52E:
PRG0:C52E  C9 00         cmp a, 0
PRG0:C530  D0 0B         bne PRG0_loc_C53D => TARGET PRG0_loc_C53D"),
    (0xC532, "\
PRG0:C532  E6 52         inc [RAM_loc_0052 => READ+WRITE RAM_loc_0052]
PRG0:C534  D0 02         bne PRG0_loc_C538 => TARGET PRG0_loc_C538"),
    (0xC536, "\
PRG0:C536  E6 53         inc [RAM_loc_0053 => READ+WRITE RAM_loc_0053]"),
    (0xC538, "\
                    PRG0_loc_C538:
PRG0:C538  E6 4D         inc [RAM_loc_004D => READ+WRITE RAM_loc_004D]
PRG0:C53A  4C 43 C5      jmp PRG0_loc_C543 => TARGET PRG0_loc_C543"),
    (0xC53D, "\
                    PRG0_loc_C53D:
PRG0:C53D  A5 1A         ld  a, [RAM_loc_001A => READ RAM_loc_001A]
PRG0:C53F  29 0C         and a, 12
PRG0:C541  D0 14         bne PRG0_loc_C557 => TARGET PRG0_loc_C557"),
    (0xC543, "\
                    PRG0_loc_C543:
PRG0:C543  A5 BF         ld  a, [RAM_loc_00BF => READ RAM_loc_00BF]
PRG0:C545  C9 00         cmp a, 0
PRG0:C547  F0 04         beq PRG0_loc_C54D => TARGET PRG0_loc_C54D"),
    (0xC549, "\
PRG0:C549  A9 00         li  a, 0
PRG0:C54B  85 C0         st  a, [RAM_loc_00C0 => WRITE RAM_loc_00C0]"),
    (0xC54D, "\
                    PRG0_loc_C54D:
PRG0:C54D  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:C54F  29 BF         and a, 0xBF"),
    (0xC551, "\
                    PRG0_loc_C551:
PRG0:C551  85 55         st  a, [RAM_loc_0055 => WRITE RAM_loc_0055]
PRG0:C553  A9 40         li  a, 0x40
PRG0:C555  85 56         st  a, [RAM_loc_0056 => WRITE RAM_loc_0056]"),
    (0xC557, "\
                    PRG0_loc_C557:
PRG0:C557  A4 57         ld  y, [RAM_loc_0057 => READ RAM_loc_0057]
PRG0:C559  EE 5E 07      inc [RAM_loc_075E => READ+WRITE RAM_loc_075E]
PRG0:C55C  AD 5E 07      ld  a, [RAM_loc_075E => READ RAM_loc_075E]
PRG0:C55F  29 03         and a, 3
PRG0:C561  D0 09         bne PRG0_loc_C56C => TARGET PRG0_loc_C56C"),
    (0xC563, "\
PRG0:C563  C0 02         cmp y, 2
PRG0:C565  90 02         bcc PRG0_loc_C569 => TARGET PRG0_loc_C569"),
    (0xC567, "\
PRG0:C567  A0 FF         li  y, 0xFF"),
    (0xC569, "\
                    PRG0_loc_C569:
PRG0:C569  C8            inc y
PRG0:C56A  84 57         st  y, [RAM_loc_0057 => WRITE RAM_loc_0057]"),
    (0xC56C, "\
                    PRG0_loc_C56C:
PRG0:C56C  60            rts "),
    (0xC56D, "\
                    PRG0_loc_C56D:
PRG0:C56D  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C56F  C9 21         cmp a, 0x21
PRG0:C571  B0 03         bcs PRG0_loc_C576 => TARGET PRG0_loc_C576"),
    (0xC573, "\
PRG0:C573  4C AD C5      jmp PRG0_loc_C5AD => TARGET PRG0_loc_C5AD"),
    (0xC576, "\
                    PRG0_loc_C576:
PRG0:C576  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C578  88            dec y
PRG0:C579  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C57B  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C57D  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC580, "\
PRG0:C580  A9 00         li  a, 0
PRG0:C582  85 8A         st  a, [RAM_loc_008A => WRITE RAM_loc_008A]
PRG0:C584  85 8B         st  a, [RAM_loc_008B => WRITE RAM_loc_008B]
PRG0:C586  A9 03         li  a, 3
PRG0:C588  85 B6         st  a, [RAM_loc_00B6 => WRITE RAM_loc_00B6]
PRG0:C58A  20 C3 C9      jsr PRG0_loc_C9C3 => TARGET PRG0_loc_C9C3"),
    (0xC58D, "\
PRG0:C58D  B0 1E         bcs PRG0_loc_C5AD => TARGET PRG0_loc_C5AD"),
    (0xC58F, "\
PRG0:C58F  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C591  88            dec y
PRG0:C592  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C594  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C596  20 68 C3      jsr PRG0_loc_C368 => TARGET PRG0_loc_C368"),
    (0xC599, "\
PRG0:C599  C9 20         cmp a, 0x20
PRG0:C59B  90 0A         bcc PRG0_loc_C5A7 => TARGET PRG0_loc_C5A7"),
    (0xC59D, "\
PRG0:C59D  C9 26         cmp a, 0x26
PRG0:C59F  B0 0C         bcs PRG0_loc_C5AD => TARGET PRG0_loc_C5AD"),
    (0xC5A1, "\
PRG0:C5A1  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xC5A4, "\
PRG0:C5A4  4C AD C5      jmp PRG0_loc_C5AD => TARGET PRG0_loc_C5AD"),
    (0xC5A7, "\
                    PRG0_loc_C5A7:
PRG0:C5A7  C9 00         cmp a, 0
PRG0:C5A9  D0 02         bne PRG0_loc_C5AD => TARGET PRG0_loc_C5AD"),
    (0xC5AB, "\
PRG0:C5AB  C6 54         dec [RAM_loc_0054 => READ+WRITE RAM_loc_0054]"),
    (0xC5AD, "\
                    PRG0_loc_C5AD:
PRG0:C5AD  A5 4D         ld  a, [RAM_loc_004D => READ RAM_loc_004D]
PRG0:C5AF  D0 14         bne PRG0_loc_C5C5 => TARGET PRG0_loc_C5C5"),
    (0xC5B1, "\
PRG0:C5B1  A5 BF         ld  a, [RAM_loc_00BF => READ RAM_loc_00BF]
PRG0:C5B3  C9 03         cmp a, 3
PRG0:C5B5  F0 04         beq PRG0_loc_C5BB => TARGET PRG0_loc_C5BB"),
    (0xC5B7, "\
PRG0:C5B7  A9 00         li  a, 0
PRG0:C5B9  85 C0         st  a, [RAM_loc_00C0 => WRITE RAM_loc_00C0]"),
    (0xC5BB, "\
                    PRG0_loc_C5BB:
PRG0:C5BB  A9 43         li  a, 0x43
PRG0:C5BD  85 56         st  a, [RAM_loc_0056 => WRITE RAM_loc_0056]"),
    (0xC5BF, "\
                    PRG0_loc_C5BF:
PRG0:C5BF  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:C5C1  29 BF         and a, 0xBF
PRG0:C5C3  85 55         st  a, [RAM_loc_0055 => WRITE RAM_loc_0055]"),
    (0xC5C5, "\
                    PRG0_loc_C5C5:
PRG0:C5C5  4C 57 C5      jmp PRG0_loc_C557 => TARGET PRG0_loc_C557"),
    (0xC5C8, "\
                    PRG0_loc_C5C8:
PRG0:C5C8  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C5CA  C9 E0         cmp a, 0xE0
PRG0:C5CC  90 03         bcc PRG0_loc_C5D1 => TARGET PRG0_loc_C5D1"),
    (0xC5CE, "\
PRG0:C5CE  4C 0B C6      jmp PRG0_loc_C60B => TARGET PRG0_loc_C60B"),
    (0xC5D1, "\
                    PRG0_loc_C5D1:
PRG0:C5D1  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C5D3  18            clr c
PRG0:C5D4  69 10         adc a, 0x10
PRG0:C5D6  A8            mov y, a
PRG0:C5D7  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C5D9  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C5DB  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC5DE, "\
PRG0:C5DE  A9 00         li  a, 0
PRG0:C5E0  85 8A         st  a, [RAM_loc_008A => WRITE RAM_loc_008A]
PRG0:C5E2  85 8B         st  a, [RAM_loc_008B => WRITE RAM_loc_008B]
PRG0:C5E4  A9 06         li  a, 6
PRG0:C5E6  85 B6         st  a, [RAM_loc_00B6 => WRITE RAM_loc_00B6]
PRG0:C5E8  20 C3 C9      jsr PRG0_loc_C9C3 => TARGET PRG0_loc_C9C3"),
    (0xC5EB, "\
PRG0:C5EB  B0 1E         bcs PRG0_loc_C60B => TARGET PRG0_loc_C60B"),
    (0xC5ED, "\
PRG0:C5ED  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C5EF  C8            inc y
PRG0:C5F0  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C5F2  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C5F4  20 68 C3      jsr PRG0_loc_C368 => TARGET PRG0_loc_C368"),
    (0xC5F7, "\
PRG0:C5F7  C9 20         cmp a, 0x20
PRG0:C5F9  90 0A         bcc PRG0_loc_C605 => TARGET PRG0_loc_C605"),
    (0xC5FB, "\
PRG0:C5FB  C9 26         cmp a, 0x26
PRG0:C5FD  B0 0C         bcs PRG0_loc_C60B => TARGET PRG0_loc_C60B"),
    (0xC5FF, "\
PRG0:C5FF  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xC602, "\
PRG0:C602  4C 0B C6      jmp PRG0_loc_C60B => TARGET PRG0_loc_C60B"),
    (0xC605, "\
                    PRG0_loc_C605:
PRG0:C605  C9 00         cmp a, 0
PRG0:C607  D0 02         bne PRG0_loc_C60B => TARGET PRG0_loc_C60B"),
    (0xC609, "\
PRG0:C609  E6 54         inc [RAM_loc_0054 => READ+WRITE RAM_loc_0054]"),
    (0xC60B, "\
                    PRG0_loc_C60B:
PRG0:C60B  A5 4D         ld  a, [RAM_loc_004D => READ RAM_loc_004D]
PRG0:C60D  D0 B6         bne PRG0_loc_C5C5 => TARGET PRG0_loc_C5C5"),
    (0xC60F, "\
PRG0:C60F  A5 BF         ld  a, [RAM_loc_00BF => READ RAM_loc_00BF]
PRG0:C611  C9 06         cmp a, 6
PRG0:C613  F0 04         beq PRG0_loc_C619 => TARGET PRG0_loc_C619"),
    (0xC615, "\
PRG0:C615  A9 00         li  a, 0
PRG0:C617  85 C0         st  a, [RAM_loc_00C0 => WRITE RAM_loc_00C0]"),
    (0xC619, "\
                    PRG0_loc_C619:
PRG0:C619  A9 46         li  a, 0x46
PRG0:C61B  85 56         st  a, [RAM_loc_0056 => WRITE RAM_loc_0056]
PRG0:C61D  4C BF C5      jmp PRG0_loc_C5BF => TARGET PRG0_loc_C5BF"),
    (0xC620, "\
                    PRG0_loc_C620:
PRG0:C620  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C622  D0 07         bne PRG0_loc_C62B => TARGET PRG0_loc_C62B"),
    (0xC624, "\
PRG0:C624  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C626  D0 03         bne PRG0_loc_C62B => TARGET PRG0_loc_C62B"),
    (0xC628, "\
PRG0:C628  4C 6E C6      jmp PRG0_loc_C66E => TARGET PRG0_loc_C66E"),
    (0xC62B, "\
                    PRG0_loc_C62B:
PRG0:C62B  A4 53         ld  y, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C62D  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C62F  D0 01         bne PRG0_loc_C632 => TARGET PRG0_loc_C632"),
    (0xC631, "\
PRG0:C631  88            dec y"),
    (0xC632, "\
                    PRG0_loc_C632:
PRG0:C632  CA            dec x
PRG0:C633  98            mov a, y
PRG0:C634  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C636  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC639, "\
PRG0:C639  A9 09         li  a, 9
PRG0:C63B  85 87         st  a, [RAM_loc_0087 => WRITE RAM_loc_0087]
PRG0:C63D  85 B6         st  a, [RAM_loc_00B6 => WRITE RAM_loc_00B6]
PRG0:C63F  20 5C C9      jsr PRG0_loc_C95C => TARGET PRG0_loc_C95C"),
    (0xC642, "\
PRG0:C642  B0 2A         bcs PRG0_loc_C66E => TARGET PRG0_loc_C66E"),
    (0xC644, "\
PRG0:C644  A4 53         ld  y, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C646  A6 52         ld  x, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C648  D0 01         bne PRG0_loc_C64B => TARGET PRG0_loc_C64B"),
    (0xC64A, "\
PRG0:C64A  88            dec y"),
    (0xC64B, "\
                    PRG0_loc_C64B:
PRG0:C64B  CA            dec x
PRG0:C64C  98            mov a, y
PRG0:C64D  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C64F  20 68 C3      jsr PRG0_loc_C368 => TARGET PRG0_loc_C368"),
    (0xC652, "\
PRG0:C652  C9 20         cmp a, 0x20
PRG0:C654  90 0A         bcc PRG0_loc_C660 => TARGET PRG0_loc_C660"),
    (0xC656, "\
PRG0:C656  C9 26         cmp a, 0x26
PRG0:C658  B0 14         bcs PRG0_loc_C66E => TARGET PRG0_loc_C66E"),
    (0xC65A, "\
PRG0:C65A  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xC65D, "\
PRG0:C65D  4C 6E C6      jmp PRG0_loc_C66E => TARGET PRG0_loc_C66E"),
    (0xC660, "\
                    PRG0_loc_C660:
PRG0:C660  C9 00         cmp a, 0
PRG0:C662  D0 0A         bne PRG0_loc_C66E => TARGET PRG0_loc_C66E"),
    (0xC664, "\
PRG0:C664  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C666  D0 02         bne PRG0_loc_C66A => TARGET PRG0_loc_C66A"),
    (0xC668, "\
PRG0:C668  C6 53         dec [RAM_loc_0053 => READ+WRITE RAM_loc_0053]"),
    (0xC66A, "\
                    PRG0_loc_C66A:
PRG0:C66A  C6 52         dec [RAM_loc_0052 => READ+WRITE RAM_loc_0052]
PRG0:C66C  18            clr c
PRG0:C66D  60            rts "),
    (0xC66E, "\
                    PRG0_loc_C66E:
PRG0:C66E  38            set c
PRG0:C66F  60            rts "),
    (0xC670, "\
                    PRG0_loc_C670:
PRG0:C670  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C672  F0 09         beq PRG0_loc_C67D => TARGET PRG0_loc_C67D"),
    (0xC674, "\
PRG0:C674  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C676  C9 F0         cmp a, 0xF0
PRG0:C678  90 03         bcc PRG0_loc_C67D => TARGET PRG0_loc_C67D"),
    (0xC67A, "\
PRG0:C67A  4C C0 C6      jmp PRG0_loc_C6C0 => TARGET PRG0_loc_C6C0"),
    (0xC67D, "\
                    PRG0_loc_C67D:
PRG0:C67D  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C67F  18            clr c
PRG0:C680  69 10         adc a, 0x10
PRG0:C682  AA            mov x, a
PRG0:C683  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C685  69 00         adc a, 0
PRG0:C687  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C689  20 2B CA      jsr PRG0_loc_CA2B => TARGET PRG0_loc_CA2B"),
    (0xC68C, "\
PRG0:C68C  A9 00         li  a, 0
PRG0:C68E  85 87         st  a, [RAM_loc_0087 => WRITE RAM_loc_0087]
PRG0:C690  85 B6         st  a, [RAM_loc_00B6 => WRITE RAM_loc_00B6]
PRG0:C692  20 5C C9      jsr PRG0_loc_C95C => TARGET PRG0_loc_C95C"),
    (0xC695, "\
PRG0:C695  B0 29         bcs PRG0_loc_C6C0 => TARGET PRG0_loc_C6C0"),
    (0xC697, "\
PRG0:C697  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C699  18            clr c
PRG0:C69A  69 01         adc a, 1
PRG0:C69C  AA            mov x, a
PRG0:C69D  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:C69F  69 00         adc a, 0
PRG0:C6A1  A4 54         ld  y, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:C6A3  20 68 C3      jsr PRG0_loc_C368 => TARGET PRG0_loc_C368"),
    (0xC6A6, "\
PRG0:C6A6  C9 20         cmp a, 0x20
PRG0:C6A8  90 0A         bcc PRG0_loc_C6B4 => TARGET PRG0_loc_C6B4"),
    (0xC6AA, "\
PRG0:C6AA  C9 26         cmp a, 0x26
PRG0:C6AC  B0 12         bcs PRG0_loc_C6C0 => TARGET PRG0_loc_C6C0"),
    (0xC6AE, "\
PRG0:C6AE  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xC6B1, "\
PRG0:C6B1  4C C0 C6      jmp PRG0_loc_C6C0 => TARGET PRG0_loc_C6C0"),
    (0xC6B4, "\
                    PRG0_loc_C6B4:
PRG0:C6B4  C9 00         cmp a, 0
PRG0:C6B6  D0 08         bne PRG0_loc_C6C0 => TARGET PRG0_loc_C6C0"),
    (0xC6B8, "\
PRG0:C6B8  E6 52         inc [RAM_loc_0052 => READ+WRITE RAM_loc_0052]
PRG0:C6BA  D0 02         bne PRG0_loc_C6BE => TARGET PRG0_loc_C6BE"),
    (0xC6BC, "\
PRG0:C6BC  E6 53         inc [RAM_loc_0053 => READ+WRITE RAM_loc_0053]"),
    (0xC6BE, "\
                    PRG0_loc_C6BE:
PRG0:C6BE  18            clr c
PRG0:C6BF  60            rts "),
    (0xC6C0, "\
                    PRG0_loc_C6C0:
PRG0:C6C0  38            set c
PRG0:C6C1  60            rts "),
    (0xC6C2, "\
                    PRG0_loc_C6C2:
PRG0:C6C2  E6 3F         inc [RAM_loc_003F => READ+WRITE RAM_loc_003F]
PRG0:C6C4  A5 3F         ld  a, [RAM_loc_003F => READ RAM_loc_003F]
PRG0:C6C6  D0 07         bne PRG0_loc_C6CF => TARGET PRG0_loc_C6CF"),
    (0xC6C8, "\
PRG0:C6C8  A9 FF         li  a, 0xFF
PRG0:C6CA  85 3F         st  a, [RAM_loc_003F => WRITE RAM_loc_003F]
PRG0:C6CC  4C D2 C6      jmp PRG0_loc_C6D2 => TARGET PRG0_loc_C6D2"),
    (0xC6CF, "\
                    PRG0_loc_C6CF:
PRG0:C6CF  20 DE C6      jsr PRG0_loc_C6DE => TARGET PRG0_loc_C6DE"),
    (0xC6D2, "\
                    PRG0_loc_C6D2:
PRG0:C6D2  20 D1 CF      jsr PRG0_loc_CFD1 => TARGET PRG0_loc_CFD1"),
    (0xC6D5, "\
PRG0:C6D5  A0 08         li  y, 8
PRG0:C6D7  20 F8 CE      jsr PRG0_loc_CEF8 => TARGET PRG0_loc_CEF8"),
    (0xC6DA, "\
PRG0:C6DA  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xC6DD, "\
PRG0:C6DD  60            rts "),
    (0xC6DE, "\
                    PRG0_loc_C6DE:
PRG0:C6DE  A5 3F         ld  a, [RAM_loc_003F => READ RAM_loc_003F]
PRG0:C6E0  C5 40         cmp a, [RAM_loc_0040 => READ RAM_loc_0040]
PRG0:C6E2  90 23         bcc PRG0_loc_C707 => TARGET PRG0_loc_C707"),
    (0xC6E4, "\
PRG0:C6E4  AD 5F 07      ld  a, [RAM_loc_075F => READ RAM_loc_075F]
PRG0:C6E7  C9 05         cmp a, 5
PRG0:C6E9  90 1C         bcc PRG0_loc_C707 => TARGET PRG0_loc_C707"),
    (0xC6EB, "\
PRG0:C6EB  A5 5B         ld  a, [RAM_loc_005B => READ RAM_loc_005B]
PRG0:C6ED  D0 18         bne PRG0_loc_C707 => TARGET PRG0_loc_C707"),
    (0xC6EF, "\
PRG0:C6EF  A9 FF         li  a, 0xFF
PRG0:C6F1  85 5B         st  a, [RAM_loc_005B => WRITE RAM_loc_005B]
PRG0:C6F3  A9 06         li  a, 6
PRG0:C6F5  85 81         st  a, [RAM_loc_0081 => WRITE RAM_loc_0081]
PRG0:C6F7  A6 59         ld  x, [RAM_loc_0059 => READ RAM_loc_0059]
PRG0:C6F9  A4 5A         ld  y, [RAM_loc_005A => READ RAM_loc_005A]
PRG0:C6FB  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC6FE, "\
PRG0:C6FE  C9 00         cmp a, 0
PRG0:C700  D0 D0         bne PRG0_loc_C6D2 => TARGET PRG0_loc_C6D2"),
    (0xC702, "\
PRG0:C702  A9 01         li  a, 1
PRG0:C704  20 33 CC      jsr PRG0_loc_CC33 => TARGET PRG0_loc_CC33"),
    (0xC707, "\
                    PRG0_loc_C707:
PRG0:C707  60            rts "),
    (0xC708, "\
                    PRG0_loc_C708:
PRG0:C708  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:C70A  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:C70C  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:C70E  C9 0C         cmp a, 12
PRG0:C710  B0 29         bcs PRG0_loc_C73B => TARGET PRG0_loc_C73B"),
    (0xC712, "\
PRG0:C712  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:C714  C9 0C         cmp a, 12
PRG0:C716  B0 11         bcs PRG0_loc_C729 => TARGET PRG0_loc_C729"),
    (0xC718, "\
PRG0:C718  8A            mov a, x
PRG0:C719  48            psh a
PRG0:C71A  98            mov a, y
PRG0:C71B  48            psh a
PRG0:C71C  20 61 C7      jsr PRG0_loc_C761 => TARGET PRG0_loc_C761"),
    (0xC71F, "\
PRG0:C71F  68            pul a
PRG0:C720  A8            mov y, a
PRG0:C721  68            pul a
PRG0:C722  AA            mov x, a
PRG0:C723  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:C725  C9 05         cmp a, 5
PRG0:C727  90 0C         bcc PRG0_loc_C735 => TARGET PRG0_loc_C735"),
    (0xC729, "\
                    PRG0_loc_C729:
PRG0:C729  8A            mov a, x
PRG0:C72A  48            psh a
PRG0:C72B  98            mov a, y
PRG0:C72C  48            psh a
PRG0:C72D  C8            inc y
PRG0:C72E  20 61 C7      jsr PRG0_loc_C761 => TARGET PRG0_loc_C761"),
    (0xC731, "\
PRG0:C731  68            pul a
PRG0:C732  A8            mov y, a
PRG0:C733  68            pul a
PRG0:C734  AA            mov x, a"),
    (0xC735, "\
                    PRG0_loc_C735:
PRG0:C735  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:C737  C9 05         cmp a, 5
PRG0:C739  90 25         bcc PRG0_loc_C760 => TARGET PRG0_loc_C760"),
    (0xC73B, "\
                    PRG0_loc_C73B:
PRG0:C73B  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:C73D  C9 0C         cmp a, 12
PRG0:C73F  B0 12         bcs PRG0_loc_C753 => TARGET PRG0_loc_C753"),
    (0xC741, "\
PRG0:C741  8A            mov a, x
PRG0:C742  48            psh a
PRG0:C743  98            mov a, y
PRG0:C744  48            psh a
PRG0:C745  E8            inc x
PRG0:C746  20 61 C7      jsr PRG0_loc_C761 => TARGET PRG0_loc_C761"),
    (0xC749, "\
PRG0:C749  68            pul a
PRG0:C74A  A8            mov y, a
PRG0:C74B  68            pul a
PRG0:C74C  AA            mov x, a
PRG0:C74D  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:C74F  C9 05         cmp a, 5
PRG0:C751  90 0D         bcc PRG0_loc_C760 => TARGET PRG0_loc_C760"),
    (0xC753, "\
                    PRG0_loc_C753:
PRG0:C753  8A            mov a, x
PRG0:C754  48            psh a
PRG0:C755  98            mov a, y
PRG0:C756  48            psh a
PRG0:C757  E8            inc x
PRG0:C758  C8            inc y
PRG0:C759  20 61 C7      jsr PRG0_loc_C761 => TARGET PRG0_loc_C761"),
    (0xC75C, "\
PRG0:C75C  68            pul a
PRG0:C75D  A8            mov y, a
PRG0:C75E  68            pul a
PRG0:C75F  AA            mov x, a"),
    (0xC760, "\
                    PRG0_loc_C760:
PRG0:C760  60            rts "),
    (0xC761, "\
                    PRG0_loc_C761:
PRG0:C761  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC764, "\
PRG0:C764  C9 19         cmp a, 0x19
PRG0:C766  B0 15         bcs PRG0_loc_C77D => TARGET PRG0_loc_C77D"),
    (0xC768, "\
PRG0:C768  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:C76A  48            psh a
PRG0:C76B  0A            shl a
PRG0:C76C  AA            mov x, a
PRG0:C76D  BD 3F 86      ld  a, [PRG0_loc_863F + x]
PRG0:C770  85 04         st  a, [RAM_loc_0004 => WRITE RAM_loc_0004]
PRG0:C772  BD 40 86      ld  a, [PRG0_loc_8640 + x]
PRG0:C775  85 05         st  a, [RAM_loc_0005 => WRITE RAM_loc_0005]
PRG0:C777  68            pul a
PRG0:C778  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:C77A  6C 04 00      jmp [RAM_loc_0004 => READ RAM_loc_0004]"),
    (0xC77D, "\
                    PRG0_loc_C77D:
PRG0:C77D  60            rts "),
    (0xC77E, "\
PRG0:C77E [355 unexplored byte(s)]
PRG0:C77E 60 A5 06 E4 08 D0 05 C9 04 90 06 60 C9 0D B0 01
PRG0:C78E 60 A5 07 C4 09 D0 05 C9 04 90 06 60 C9 0D B0 01
PRG0:C79E 60 E6 5D 60 A9 01 18 65 3E 90 02 A9 FF 85 3E 20
PRG0:C7AE DD B1 A9 00 20 33 CC 20 C0 CF 20 09 A7 60 A9 03
PRG0:C7BE 4C A4 C7 A9 0A 4C A4 C7 20 DD B1 A9 00 20 33 CC
PRG0:C7CE EE 5F 07 A9 FF 8D 70 07 20 DE C6 A0 1C 20 F8 CE
PRG0:C7DE 20 83 CF 20 09 A7 60 20 DD B1 A9 00 20 33 CC E6
PRG0:C7EE 46 A5 46 C9 06 90 04 A9 05 85 46 20 09 A7 60 20
          ..."),
    (0xC8E1, "\
                    PRG0_loc_C8E1:
PRG0:C8E1  90 78         bcc PRG0_loc_C95B => TARGET PRG0_loc_C95B"),
    (0xC8E3, "\
PRG0:C8E3  08            psh p
PRG0:C8E4  48            psh a
PRG0:C8E5  C9 19         cmp a, 0x19
PRG0:C8E7  90 70         bcc PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC8E9, "\
PRG0:C8E9  C9 23         cmp a, 0x23
PRG0:C8EB  B0 6C         bcs PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC8ED, "\
PRG0:C8ED  A5 87         ld  a, [RAM_loc_0087 => READ RAM_loc_0087]
PRG0:C8EF  F0 34         beq PRG0_loc_C925 => TARGET PRG0_loc_C925"),
    (0xC8F1, "\
PRG0:C8F1  A5 88         ld  a, [RAM_loc_0088 => READ RAM_loc_0088]
PRG0:C8F3  D0 0B         bne PRG0_loc_C900 => TARGET PRG0_loc_C900"),
    (0xC8F5, "\
PRG0:C8F5  A9 00         li  a, 0
PRG0:C8F7  85 8A         st  a, [RAM_loc_008A => WRITE RAM_loc_008A]
PRG0:C8F9  A9 01         li  a, 1
PRG0:C8FB  85 88         st  a, [RAM_loc_0088 => WRITE RAM_loc_0088]
PRG0:C8FD  4C 59 C9      jmp PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC900, "\
                    PRG0_loc_C900:
PRG0:C900  A5 8A         ld  a, [RAM_loc_008A => READ RAM_loc_008A]
PRG0:C902  C9 1E         cmp a, 0x1E
PRG0:C904  90 53         bcc PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC906, "\
PRG0:C906  CA            dec x
PRG0:C907  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC90A, "\
PRG0:C90A  E8            inc x
PRG0:C90B  B0 4C         bcs PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC90D, "\
PRG0:C90D  CA            dec x
PRG0:C90E  C8            inc y
PRG0:C90F  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC912, "\
PRG0:C912  E8            inc x
PRG0:C913  88            dec y
PRG0:C914  A9 09         li  a, 9
PRG0:C916  90 02         bcc PRG0_loc_C91A => TARGET PRG0_loc_C91A"),
    (0xC918, "\
PRG0:C918  A9 08         li  a, 8"),
    (0xC91A, "\
                    PRG0_loc_C91A:
PRG0:C91A  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:C91C  68            pul a
PRG0:C91D  20 BB C2      jsr PRG0_loc_C2BB => TARGET PRG0_loc_C2BB"),
    (0xC920, "\
PRG0:C920  B0 38         bcs PRG0_loc_C95A => TARGET PRG0_loc_C95A"),
    (0xC922, "\
PRG0:C922  4C 56 C9      jmp PRG0_loc_C956 => TARGET PRG0_loc_C956"),
    (0xC925, "\
                    PRG0_loc_C925:
PRG0:C925  A5 89         ld  a, [RAM_loc_0089 => READ RAM_loc_0089]
PRG0:C927  D0 0B         bne PRG0_loc_C934 => TARGET PRG0_loc_C934"),
    (0xC929, "\
PRG0:C929  A9 00         li  a, 0
PRG0:C92B  85 8B         st  a, [RAM_loc_008B => WRITE RAM_loc_008B]
PRG0:C92D  A9 01         li  a, 1
PRG0:C92F  85 89         st  a, [RAM_loc_0089 => WRITE RAM_loc_0089]
PRG0:C931  4C 59 C9      jmp PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC934, "\
                    PRG0_loc_C934:
PRG0:C934  A5 8B         ld  a, [RAM_loc_008B => READ RAM_loc_008B]
PRG0:C936  C9 1E         cmp a, 0x1E
PRG0:C938  90 1F         bcc PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC93A, "\
PRG0:C93A  E8            inc x
PRG0:C93B  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC93E, "\
PRG0:C93E  CA            dec x
PRG0:C93F  B0 18         bcs PRG0_loc_C959 => TARGET PRG0_loc_C959"),
    (0xC941, "\
PRG0:C941  E8            inc x
PRG0:C942  C8            inc y
PRG0:C943  20 D1 B6      jsr PRG0_loc_B6D1 => TARGET PRG0_loc_B6D1"),
    (0xC946, "\
PRG0:C946  CA            dec x
PRG0:C947  88            dec y
PRG0:C948  A9 00         li  a, 0
PRG0:C94A  90 02         bcc PRG0_loc_C94E => TARGET PRG0_loc_C94E"),
    (0xC94C, "\
PRG0:C94C  A9 01         li  a, 1"),
    (0xC94E, "\
                    PRG0_loc_C94E:
PRG0:C94E  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:C950  68            pul a
PRG0:C951  20 BB C2      jsr PRG0_loc_C2BB => TARGET PRG0_loc_C2BB"),
    (0xC954, "\
PRG0:C954  B0 04         bcs PRG0_loc_C95A => TARGET PRG0_loc_C95A"),
    (0xC956, "\
                    PRG0_loc_C956:
PRG0:C956  28            pul p
PRG0:C957  18            clr c
PRG0:C958  60            rts "),
    (0xC959, "\
                    PRG0_loc_C959:
PRG0:C959  68            pul a"),
    (0xC95A, "\
                    PRG0_loc_C95A:
PRG0:C95A  28            pul p"),
    (0xC95B, "\
                    PRG0_loc_C95B:
PRG0:C95B  60            rts "),
    (0xC95C, "\
                    PRG0_loc_C95C:
PRG0:C95C  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:C95E  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:C960  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:C962  C9 05         cmp a, 5
PRG0:C964  B0 1D         bcs PRG0_loc_C983 => TARGET PRG0_loc_C983"),
    (0xC966, "\
PRG0:C966  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC969, "\
PRG0:C969  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC96C, "\
PRG0:C96C  20 E1 C8      jsr PRG0_loc_C8E1 => TARGET PRG0_loc_C8E1"),
    (0xC96F, "\
PRG0:C96F  B0 50         bcs PRG0_loc_C9C1 => TARGET PRG0_loc_C9C1"),
    (0xC971, "\
PRG0:C971  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:C973  F0 4A         beq PRG0_loc_C9BF => TARGET PRG0_loc_C9BF"),
    (0xC975, "\
PRG0:C975  C8            inc y
PRG0:C976  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC979, "\
PRG0:C979  20 CA CA      jsr PRG0_loc_CACA => TARGET PRG0_loc_CACA"),
    (0xC97C, "\
PRG0:C97C  90 41         bcc PRG0_loc_C9BF => TARGET PRG0_loc_C9BF"),
    (0xC97E, "\
PRG0:C97E  C6 54         dec [RAM_loc_0054 => READ+WRITE RAM_loc_0054]
PRG0:C980  4C BF C9      jmp PRG0_loc_C9BF => TARGET PRG0_loc_C9BF"),
    (0xC983, "\
                    PRG0_loc_C983:
PRG0:C983  C9 0C         cmp a, 12
PRG0:C985  90 1A         bcc PRG0_loc_C9A1 => TARGET PRG0_loc_C9A1"),
    (0xC987, "\
PRG0:C987  C8            inc y
PRG0:C988  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC98B, "\
PRG0:C98B  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC98E, "\
PRG0:C98E  20 E1 C8      jsr PRG0_loc_C8E1 => TARGET PRG0_loc_C8E1"),
    (0xC991, "\
PRG0:C991  B0 2E         bcs PRG0_loc_C9C1 => TARGET PRG0_loc_C9C1"),
    (0xC993, "\
PRG0:C993  88            dec y
PRG0:C994  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC997, "\
PRG0:C997  20 CA CA      jsr PRG0_loc_CACA => TARGET PRG0_loc_CACA"),
    (0xC99A, "\
PRG0:C99A  90 23         bcc PRG0_loc_C9BF => TARGET PRG0_loc_C9BF"),
    (0xC99C, "\
PRG0:C99C  E6 54         inc [RAM_loc_0054 => READ+WRITE RAM_loc_0054]
PRG0:C99E  4C BF C9      jmp PRG0_loc_C9BF => TARGET PRG0_loc_C9BF"),
    (0xC9A1, "\
                    PRG0_loc_C9A1:
PRG0:C9A1  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9A4, "\
PRG0:C9A4  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC9A7, "\
PRG0:C9A7  90 0A         bcc PRG0_loc_C9B3 => TARGET PRG0_loc_C9B3"),
    (0xC9A9, "\
PRG0:C9A9  C8            inc y
PRG0:C9AA  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9AD, "\
PRG0:C9AD  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC9B0, "\
PRG0:C9B0  4C C1 C9      jmp PRG0_loc_C9C1 => TARGET PRG0_loc_C9C1"),
    (0xC9B3, "\
                    PRG0_loc_C9B3:
PRG0:C9B3  C8            inc y
PRG0:C9B4  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9B7, "\
PRG0:C9B7  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC9BA, "\
PRG0:C9BA  20 E1 C8      jsr PRG0_loc_C8E1 => TARGET PRG0_loc_C8E1"),
    (0xC9BD, "\
PRG0:C9BD  B0 02         bcs PRG0_loc_C9C1 => TARGET PRG0_loc_C9C1"),
    (0xC9BF, "\
                    PRG0_loc_C9BF:
PRG0:C9BF  18            clr c
PRG0:C9C0  60            rts "),
    (0xC9C1, "\
                    PRG0_loc_C9C1:
PRG0:C9C1  38            set c
PRG0:C9C2  60            rts "),
    (0xC9C3, "\
                    PRG0_loc_C9C3:
PRG0:C9C3  A6 08         ld  x, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:C9C5  A4 09         ld  y, [RAM_loc_0009 => READ RAM_loc_0009]
PRG0:C9C7  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:C9C9  C9 05         cmp a, 5
PRG0:C9CB  B0 20         bcs PRG0_loc_C9ED => TARGET PRG0_loc_C9ED"),
    (0xC9CD, "\
PRG0:C9CD  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9D0, "\
PRG0:C9D0  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC9D3, "\
PRG0:C9D3  B0 54         bcs PRG0_loc_CA29 => TARGET PRG0_loc_CA29"),
    (0xC9D5, "\
PRG0:C9D5  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:C9D7  F0 4E         beq PRG0_loc_CA27 => TARGET PRG0_loc_CA27"),
    (0xC9D9, "\
PRG0:C9D9  E8            inc x
PRG0:C9DA  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9DD, "\
PRG0:C9DD  20 CA CA      jsr PRG0_loc_CACA => TARGET PRG0_loc_CACA"),
    (0xC9E0, "\
PRG0:C9E0  90 45         bcc PRG0_loc_CA27 => TARGET PRG0_loc_CA27"),
    (0xC9E2, "\
PRG0:C9E2  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:C9E4  D0 02         bne PRG0_loc_C9E8 => TARGET PRG0_loc_C9E8"),
    (0xC9E6, "\
PRG0:C9E6  C6 53         dec [RAM_loc_0053 => READ+WRITE RAM_loc_0053]"),
    (0xC9E8, "\
                    PRG0_loc_C9E8:
PRG0:C9E8  C6 52         dec [RAM_loc_0052 => READ+WRITE RAM_loc_0052]
PRG0:C9EA  4C 27 CA      jmp PRG0_loc_CA27 => TARGET PRG0_loc_CA27"),
    (0xC9ED, "\
                    PRG0_loc_C9ED:
PRG0:C9ED  C9 0C         cmp a, 12
PRG0:C9EF  90 1B         bcc PRG0_loc_CA0C => TARGET PRG0_loc_CA0C"),
    (0xC9F1, "\
PRG0:C9F1  E8            inc x
PRG0:C9F2  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9F5, "\
PRG0:C9F5  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xC9F8, "\
PRG0:C9F8  B0 2F         bcs PRG0_loc_CA29 => TARGET PRG0_loc_CA29"),
    (0xC9FA, "\
PRG0:C9FA  CA            dec x
PRG0:C9FB  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xC9FE, "\
PRG0:C9FE  20 CA CA      jsr PRG0_loc_CACA => TARGET PRG0_loc_CACA"),
    (0xCA01, "\
PRG0:CA01  90 24         bcc PRG0_loc_CA27 => TARGET PRG0_loc_CA27"),
    (0xCA03, "\
PRG0:CA03  E6 52         inc [RAM_loc_0052 => READ+WRITE RAM_loc_0052]
PRG0:CA05  D0 20         bne PRG0_loc_CA27 => TARGET PRG0_loc_CA27"),
    (0xCA07, "\
PRG0:CA07  E6 53         inc [RAM_loc_0053 => READ+WRITE RAM_loc_0053]
PRG0:CA09  4C 27 CA      jmp PRG0_loc_CA27 => TARGET PRG0_loc_CA27"),
    (0xCA0C, "\
                    PRG0_loc_CA0C:
PRG0:CA0C  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xCA0F, "\
PRG0:CA0F  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xCA12, "\
PRG0:CA12  90 0A         bcc PRG0_loc_CA1E => TARGET PRG0_loc_CA1E"),
    (0xCA14, "\
PRG0:CA14  E8            inc x
PRG0:CA15  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xCA18, "\
PRG0:CA18  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xCA1B, "\
PRG0:CA1B  4C 29 CA      jmp PRG0_loc_CA29 => TARGET PRG0_loc_CA29"),
    (0xCA1E, "\
                    PRG0_loc_CA1E:
PRG0:CA1E  E8            inc x
PRG0:CA1F  20 45 CA      jsr PRG0_loc_CA45 => TARGET PRG0_loc_CA45"),
    (0xCA22, "\
PRG0:CA22  20 BF CA      jsr PRG0_loc_CABF => TARGET PRG0_loc_CABF"),
    (0xCA25, "\
PRG0:CA25  B0 02         bcs PRG0_loc_CA29 => TARGET PRG0_loc_CA29"),
    (0xCA27, "\
                    PRG0_loc_CA27:
PRG0:CA27  18            clr c
PRG0:CA28  60            rts "),
    (0xCA29, "\
                    PRG0_loc_CA29:
PRG0:CA29  38            set c
PRG0:CA2A  60            rts "),
    (0xCA2B, "\
                    PRG0_loc_CA2B:
PRG0:CA2B  4A            shr a
PRG0:CA2C  8A            mov a, x
PRG0:CA2D  6A            ror a
PRG0:CA2E  4A            shr a
PRG0:CA2F  4A            shr a
PRG0:CA30  4A            shr a
PRG0:CA31  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:CA33  8A            mov a, x
PRG0:CA34  29 0F         and a, 15
PRG0:CA36  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:CA38  98            mov a, y
PRG0:CA39  4A            shr a
PRG0:CA3A  4A            shr a
PRG0:CA3B  4A            shr a
PRG0:CA3C  4A            shr a
PRG0:CA3D  85 09         st  a, [RAM_loc_0009 => WRITE RAM_loc_0009]
PRG0:CA3F  98            mov a, y
PRG0:CA40  29 0F         and a, 15
PRG0:CA42  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:CA44  60            rts "),
    (0xCA45, "\
                    PRG0_loc_CA45:
PRG0:CA45  84 0C         st  y, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:CA47  86 0A         st  x, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:CA49  A9 00         li  a, 0
PRG0:CA4B  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:CA4D  88            dec y
PRG0:CA4E  88            dec y
PRG0:CA4F  98            mov a, y
PRG0:CA50  0A            shl a
PRG0:CA51  0A            shl a
PRG0:CA52  0A            shl a
PRG0:CA53  0A            shl a
PRG0:CA54  0A            shl a
PRG0:CA55  26 0B         rol [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:CA57  05 0A         or  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CA59  18            clr c
PRG0:CA5A  69 00         adc a, 0
PRG0:CA5C  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:CA5E  A9 03         li  a, 3
PRG0:CA60  18            clr c
PRG0:CA61  65 0B         adc a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:CA63  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:CA65  A0 00         li  y, 0
PRG0:CA67  B1 0A         ld  a, [[RAM_loc_000A => READ RAM_loc_000A] + y]
PRG0:CA69  85 B3         st  a, [RAM_loc_00B3 => WRITE RAM_loc_00B3]
PRG0:CA6B  29 7F         and a, 0x7F
PRG0:CA6D  A4 0C         ld  y, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CA6F  60            rts "),
    (0xCA70, "\
                    PRG0_loc_CA70:
PRG0:CA70  48            psh a
PRG0:CA71  A5 B8         ld  a, [RAM_loc_00B8 => READ RAM_loc_00B8]
PRG0:CA73  D0 48         bne PRG0_loc_CABD => TARGET PRG0_loc_CABD"),
    (0xCA75, "\
PRG0:CA75  A5 8F         ld  a, [RAM_loc_008F => READ RAM_loc_008F]
PRG0:CA77  D0 44         bne PRG0_loc_CABD => TARGET PRG0_loc_CABD"),
    (0xCA79, "\
PRG0:CA79  A5 56         ld  a, [RAM_loc_0056 => READ RAM_loc_0056]
PRG0:CA7B  C9 43         cmp a, 0x43
PRG0:CA7D  B0 10         bcs PRG0_loc_CA8F => TARGET PRG0_loc_CA8F"),
    (0xCA7F, "\
PRG0:CA7F  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:CA81  29 40         and a, 0x40
PRG0:CA83  F0 05         beq PRG0_loc_CA8A => TARGET PRG0_loc_CA8A"),
    (0xCA85, "\
PRG0:CA85  A9 09         li  a, 9
PRG0:CA87  4C 9A CA      jmp PRG0_loc_CA9A => TARGET PRG0_loc_CA9A"),
    (0xCA8A, "\
                    PRG0_loc_CA8A:
PRG0:CA8A  A9 00         li  a, 0
PRG0:CA8C  4C 9A CA      jmp PRG0_loc_CA9A => TARGET PRG0_loc_CA9A"),
    (0xCA8F, "\
                    PRG0_loc_CA8F:
PRG0:CA8F  C9 46         cmp a, 0x46
PRG0:CA91  B0 05         bcs PRG0_loc_CA98 => TARGET PRG0_loc_CA98"),
    (0xCA93, "\
PRG0:CA93  A9 03         li  a, 3
PRG0:CA95  4C 9A CA      jmp PRG0_loc_CA9A => TARGET PRG0_loc_CA9A"),
    (0xCA98, "\
                    PRG0_loc_CA98:
PRG0:CA98  A9 06         li  a, 6"),
    (0xCA9A, "\
                    PRG0_loc_CA9A:
PRG0:CA9A  C5 B6         cmp a, [RAM_loc_00B6 => READ RAM_loc_00B6]
PRG0:CA9C  D0 1F         bne PRG0_loc_CABD => TARGET PRG0_loc_CABD"),
    (0xCA9E, "\
PRG0:CA9E  C5 BF         cmp a, [RAM_loc_00BF => READ RAM_loc_00BF]
PRG0:CAA0  F0 09         beq PRG0_loc_CAAB => TARGET PRG0_loc_CAAB"),
    (0xCAA2, "\
PRG0:CAA2  85 BF         st  a, [RAM_loc_00BF => WRITE RAM_loc_00BF]
PRG0:CAA4  A9 00         li  a, 0
PRG0:CAA6  85 C0         st  a, [RAM_loc_00C0 => WRITE RAM_loc_00C0]
PRG0:CAA8  4C BD CA      jmp PRG0_loc_CABD => TARGET PRG0_loc_CABD"),
    (0xCAAB, "\
                    PRG0_loc_CAAB:
PRG0:CAAB  E6 C0         inc [RAM_loc_00C0 => READ+WRITE RAM_loc_00C0]
PRG0:CAAD  A5 C0         ld  a, [RAM_loc_00C0 => READ RAM_loc_00C0]
PRG0:CAAF  C9 06         cmp a, 6
PRG0:CAB1  90 0A         bcc PRG0_loc_CABD => TARGET PRG0_loc_CABD"),
    (0xCAB3, "\
PRG0:CAB3  A9 3C         li  a, 0x3C
PRG0:CAB5  85 8F         st  a, [RAM_loc_008F => WRITE RAM_loc_008F]
PRG0:CAB7  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:CAB9  09 03         or  a, 3
PRG0:CABB  85 55         st  a, [RAM_loc_0055 => WRITE RAM_loc_0055]"),
    (0xCABD, "\
                    PRG0_loc_CABD:
PRG0:CABD  68            pul a
PRG0:CABE  60            rts "),
    (0xCABF, "\
                    PRG0_loc_CABF:
PRG0:CABF  C9 20         cmp a, 0x20
PRG0:CAC1  90 07         bcc PRG0_loc_CACA => TARGET PRG0_loc_CACA"),
    (0xCAC3, "\
PRG0:CAC3  C9 26         cmp a, 0x26
PRG0:CAC5  B0 03         bcs PRG0_loc_CACA => TARGET PRG0_loc_CACA"),
    (0xCAC7, "\
PRG0:CAC7  20 70 CA      jsr PRG0_loc_CA70 => TARGET PRG0_loc_CA70"),
    (0xCACA, "\
                    PRG0_loc_CACA:
PRG0:CACA  C9 2C         cmp a, 0x2C
PRG0:CACC  B0 3A         bcs PRG0_loc_CB08 => TARGET PRG0_loc_CB08"),
    (0xCACE, "\
PRG0:CACE  C9 27         cmp a, 0x27
PRG0:CAD0  F0 03         beq PRG0_loc_CAD5 => TARGET PRG0_loc_CAD5"),
    (0xCAD2, "\
PRG0:CAD2  C9 19         cmp a, 0x19
PRG0:CAD4  60            rts "),
    (0xCAD5, "\
                    PRG0_loc_CAD5:
PRG0:CAD5  48            psh a
PRG0:CAD6  A5 B6         ld  a, [RAM_loc_00B6 => READ RAM_loc_00B6]
PRG0:CAD8  C9 06         cmp a, 6
PRG0:CADA  B0 16         bcs PRG0_loc_CAF2 => TARGET PRG0_loc_CAF2"),
    (0xCADC, "\
PRG0:CADC  C9 03         cmp a, 3
PRG0:CADE  B0 09         bcs PRG0_loc_CAE9 => TARGET PRG0_loc_CAE9"),
    (0xCAE0, "\
PRG0:CAE0  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:CAE2  C9 04         cmp a, 4
PRG0:CAE4  90 2A         bcc PRG0_loc_CB10 => TARGET PRG0_loc_CB10"),
    (0xCAE6, "\
PRG0:CAE6  4C 0D CB      jmp PRG0_loc_CB0D => TARGET PRG0_loc_CB0D"),
    (0xCAE9, "\
                    PRG0_loc_CAE9:
PRG0:CAE9  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:CAEB  C9 0C         cmp a, 12
PRG0:CAED  B0 21         bcs PRG0_loc_CB10 => TARGET PRG0_loc_CB10"),
    (0xCAEF, "\
PRG0:CAEF  4C 0D CB      jmp PRG0_loc_CB0D => TARGET PRG0_loc_CB0D"),
    (0xCAF2, "\
                    PRG0_loc_CAF2:
PRG0:CAF2  C9 09         cmp a, 9
PRG0:CAF4  B0 09         bcs PRG0_loc_CAFF => TARGET PRG0_loc_CAFF"),
    (0xCAF6, "\
PRG0:CAF6  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:CAF8  C9 04         cmp a, 4
PRG0:CAFA  90 14         bcc PRG0_loc_CB10 => TARGET PRG0_loc_CB10"),
    (0xCAFC, "\
PRG0:CAFC  4C 0D CB      jmp PRG0_loc_CB0D => TARGET PRG0_loc_CB0D"),
    (0xCAFF, "\
                    PRG0_loc_CAFF:
PRG0:CAFF  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:CB01  C9 0C         cmp a, 12
PRG0:CB03  B0 0B         bcs PRG0_loc_CB10 => TARGET PRG0_loc_CB10"),
    (0xCB05, "\
PRG0:CB05  4C 0D CB      jmp PRG0_loc_CB0D => TARGET PRG0_loc_CB0D"),
    (0xCB08, "\
                    PRG0_loc_CB08:
PRG0:CB08  48            psh a
PRG0:CB09  A5 48         ld  a, [RAM_loc_0048 => READ RAM_loc_0048]
PRG0:CB0B  F0 03         beq PRG0_loc_CB10 => TARGET PRG0_loc_CB10"),
    (0xCB0D, "\
                    PRG0_loc_CB0D:
PRG0:CB0D  68            pul a
PRG0:CB0E  18            clr c
PRG0:CB0F  60            rts "),
    (0xCB10, "\
                    PRG0_loc_CB10:
PRG0:CB10  68            pul a
PRG0:CB11  38            set c
PRG0:CB12  60            rts "),
    (0xCB13, "\
                    PRG0_loc_CB13:
PRG0:CB13  A9 38         li  a, 0x38
PRG0:CB15  18            clr c
PRG0:CB16  65 4E         adc a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:CB18  0A            shl a
PRG0:CB19  0A            shl a
PRG0:CB1A  D0 04         bne PRG0_loc_CB20 => TARGET PRG0_loc_CB20"),
    (0xCB1C, "\
PRG0:CB1C  A5 4E         ld  a, [RAM_loc_004E => READ RAM_loc_004E]
PRG0:CB1E  0A            shl a
PRG0:CB1F  0A            shl a"),
    (0xCB20, "\
                    PRG0_loc_CB20:
PRG0:CB20  AA            mov x, a
PRG0:CB21  A5 54         ld  a, [RAM_loc_0054 => READ RAM_loc_0054]
PRG0:CB23  38            set c
PRG0:CB24  E9 01         sbc a, 1
PRG0:CB26  9D 00 02      st  a, [RAM_loc_0200 + x]
PRG0:CB29  9D 04 02      st  a, [RAM_loc_0204 + x]
PRG0:CB2C  A5 56         ld  a, [RAM_loc_0056 => READ RAM_loc_0056]
PRG0:CB2E  18            clr c
PRG0:CB2F  65 57         adc a, [RAM_loc_0057 => READ RAM_loc_0057]
PRG0:CB31  A8            mov y, a
PRG0:CB32  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:CB34  29 40         and a, 0x40
PRG0:CB36  D0 0F         bne PRG0_loc_CB47 => TARGET PRG0_loc_CB47"),
    (0xCB38, "\
PRG0:CB38  B9 71 86      ld  a, [PRG0_loc_8671 + y]
PRG0:CB3B  9D 01 02      st  a, [RAM_loc_0201 + x]
PRG0:CB3E  18            clr c
PRG0:CB3F  69 02         adc a, 2
PRG0:CB41  9D 05 02      st  a, [RAM_loc_0205 + x]
PRG0:CB44  4C 53 CB      jmp PRG0_loc_CB53 => TARGET PRG0_loc_CB53"),
    (0xCB47, "\
                    PRG0_loc_CB47:
PRG0:CB47  B9 71 86      ld  a, [PRG0_loc_8671 + y]
PRG0:CB4A  9D 05 02      st  a, [RAM_loc_0205 + x]
PRG0:CB4D  18            clr c
PRG0:CB4E  69 02         adc a, 2
PRG0:CB50  9D 01 02      st  a, [RAM_loc_0201 + x]"),
    (0xCB53, "\
                    PRG0_loc_CB53:
PRG0:CB53  A5 53         ld  a, [RAM_loc_0053 => READ RAM_loc_0053]
PRG0:CB55  29 01         and a, 1
PRG0:CB57  D0 1C         bne PRG0_loc_CB75 => TARGET PRG0_loc_CB75"),
    (0xCB59, "\
PRG0:CB59  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:CB5B  C9 79         cmp a, 0x79
PRG0:CB5D  B0 06         bcs PRG0_loc_CB65 => TARGET PRG0_loc_CB65"),
    (0xCB5F, "\
PRG0:CB5F  A8            mov y, a
PRG0:CB60  A9 00         li  a, 0
PRG0:CB62  4C 6A CB      jmp PRG0_loc_CB6A => TARGET PRG0_loc_CB6A"),
    (0xCB65, "\
                    PRG0_loc_CB65:
PRG0:CB65  A0 78         li  y, 0x78
PRG0:CB67  38            set c
PRG0:CB68  E9 78         sbc a, 0x78"),
    (0xCB6A, "\
                    PRG0_loc_CB6A:
PRG0:CB6A  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:CB6C  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:CB6E  29 FE         and a, 0xFE
PRG0:CB70  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:CB72  4C 86 CB      jmp PRG0_loc_CB86 => TARGET PRG0_loc_CB86"),
    (0xCB75, "\
                    PRG0_loc_CB75:
PRG0:CB75  A5 52         ld  a, [RAM_loc_0052 => READ RAM_loc_0052]
PRG0:CB77  C9 78         cmp a, 0x78
PRG0:CB79  90 EA         bcc PRG0_loc_CB65 => TARGET PRG0_loc_CB65"),
    (0xCB7B, "\
PRG0:CB7B  A8            mov y, a
PRG0:CB7C  A9 00         li  a, 0
PRG0:CB7E  85 10         st  a, [RAM_loc_0010 => WRITE RAM_loc_0010]
PRG0:CB80  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:CB82  09 01         or  a, 1
PRG0:CB84  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]"),
    (0xCB86, "\
                    PRG0_loc_CB86:
PRG0:CB86  A5 55         ld  a, [RAM_loc_0055 => READ RAM_loc_0055]
PRG0:CB88  9D 02 02      st  a, [RAM_loc_0202 + x]
PRG0:CB8B  9D 06 02      st  a, [RAM_loc_0206 + x]
PRG0:CB8E  98            mov a, y
PRG0:CB8F  9D 03 02      st  a, [RAM_loc_0203 + x]
PRG0:CB92  18            clr c
PRG0:CB93  69 08         adc a, 8
PRG0:CB95  9D 07 02      st  a, [RAM_loc_0207 + x]
PRG0:CB98  60            rts "),
    (0xCB99, "\
                    PRG0_loc_CB99:
PRG0:CB99  20 65 FF      jsr PRG0_loc_FF65 => TARGET PRG0_loc_FF65"),
    (0xCB9C, "\
PRG0:CB9C  20 E3 C0      jsr PRG0_loc_C0E3 => TARGET PRG0_loc_C0E3"),
    (0xCB9F, "\
PRG0:CB9F  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xCBA2, "\
PRG0:CBA2  20 9A CF      jsr PRG0_loc_CF9A => TARGET PRG0_loc_CF9A"),
    (0xCBA5, "\
PRG0:CBA5  20 AD CF      jsr PRG0_loc_CFAD => TARGET PRG0_loc_CFAD"),
    (0xCBA8, "\
PRG0:CBA8  20 C0 CF      jsr PRG0_loc_CFC0 => TARGET PRG0_loc_CFC0"),
    (0xCBAB, "\
PRG0:CBAB  20 D1 CF      jsr PRG0_loc_CFD1 => TARGET PRG0_loc_CFD1"),
    (0xCBAE, "\
PRG0:CBAE  20 FB CF      jsr PRG0_loc_CFFB => TARGET PRG0_loc_CFFB"),
    (0xCBB1, "\
PRG0:CBB1  A9 FF         li  a, 0xFF
PRG0:CBB3  8D 70 07      st  a, [RAM_loc_0770 => WRITE RAM_loc_0770]
PRG0:CBB6  8D 73 07      st  a, [RAM_loc_0773 => WRITE RAM_loc_0773]
PRG0:CBB9  60            rts "),
    (0xCBBA, "\
                    PRG0_loc_CBBA:
PRG0:CBBA  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:CBBD  A9 23         li  a, 0x23
PRG0:CBBF  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CBC2  A9 C3         li  a, 0xC3
PRG0:CBC4  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CBC7  A9 30         li  a, 0x30
PRG0:CBC9  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CBCC  A2 83         li  x, 0x83
PRG0:CBCE  A0 32         li  y, 0x32
PRG0:CBD0  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBD3, "\
PRG0:CBD3  A2 83         li  x, 0x83
PRG0:CBD5  A0 3A         li  y, 0x3A
PRG0:CBD7  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBDA, "\
PRG0:CBDA  A2 83         li  x, 0x83
PRG0:CBDC  A0 3E         li  y, 0x3E
PRG0:CBDE  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBE1, "\
PRG0:CBE1  A2 83         li  x, 0x83
PRG0:CBE3  A0 42         li  y, 0x42
PRG0:CBE5  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBE8, "\
PRG0:CBE8  A2 83         li  x, 0x83
PRG0:CBEA  A0 46         li  y, 0x46
PRG0:CBEC  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBEF, "\
PRG0:CBEF  A2 83         li  x, 0x83
PRG0:CBF1  A0 4A         li  y, 0x4A
PRG0:CBF3  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBF6, "\
PRG0:CBF6  A2 83         li  x, 0x83
PRG0:CBF8  A0 52         li  y, 0x52
PRG0:CBFA  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCBFD, "\
PRG0:CBFD  A2 83         li  x, 0x83
PRG0:CBFF  A0 4E         li  y, 0x4E
PRG0:CC01  20 76 D0      jsr PRG0_loc_D076 => TARGET PRG0_loc_D076"),
    (0xCC04, "\
PRG0:CC04  60            rts "),
    (0xCC05, "\
                    PRG0_loc_CC05:
PRG0:CC05  A9 00         li  a, 0
PRG0:CC07  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:CC09  A9 03         li  a, 3
PRG0:CC0B  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:CC0D  A0 02         li  y, 2"),
    (0xCC0F, "\
                    PRG0_loc_CC0F:
PRG0:CC0F  A2 00         li  x, 0"),
    (0xCC11, "\
                    PRG0_loc_CC11:
PRG0:CC11  84 08         st  y, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:CC13  A0 00         li  y, 0
PRG0:CC15  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:CC17  C9 0C         cmp a, 12
PRG0:CC19  D0 02         bne PRG0_loc_CC1D => TARGET PRG0_loc_CC1D"),
    (0xCC1B, "\
PRG0:CC1B  A9 00         li  a, 0"),
    (0xCC1D, "\
                    PRG0_loc_CC1D:
PRG0:CC1D  A4 08         ld  y, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:CC1F  20 0F CD      jsr PRG0_loc_CD0F => TARGET PRG0_loc_CD0F"),
    (0xCC22, "\
PRG0:CC22  E6 06         inc [RAM_loc_0006 => READ+WRITE RAM_loc_0006]
PRG0:CC24  D0 02         bne PRG0_loc_CC28 => TARGET PRG0_loc_CC28"),
    (0xCC26, "\
PRG0:CC26  E6 07         inc [RAM_loc_0007 => READ+WRITE RAM_loc_0007]"),
    (0xCC28, "\
                    PRG0_loc_CC28:
PRG0:CC28  E8            inc x
PRG0:CC29  E0 20         cmp x, 0x20
PRG0:CC2B  90 E4         bcc PRG0_loc_CC11 => TARGET PRG0_loc_CC11"),
    (0xCC2D, "\
PRG0:CC2D  C8            inc y
PRG0:CC2E  C0 0F         cmp y, 15
PRG0:CC30  90 DD         bcc PRG0_loc_CC0F => TARGET PRG0_loc_CC0F"),
    (0xCC32, "\
PRG0:CC32  60            rts "),
    (0xCC33, "\
                    PRG0_loc_CC33:
PRG0:CC33  C9 FD         cmp a, 0xFD
PRG0:CC35  D0 0A         bne PRG0_loc_CC41 => TARGET PRG0_loc_CC41"),
    (0xCC37, "\
PRG0:CC37  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:CC39  84 0D         st  y, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:CC3B  20 03 B2      jsr PRG0_loc_B203 => TARGET PRG0_loc_B203"),
    (0xCC3E, "\
PRG0:CC3E  4C 66 CC      jmp PRG0_loc_CC66 => TARGET PRG0_loc_CC66"),
    (0xCC41, "\
                    PRG0_loc_CC41:
PRG0:CC41  C9 00         cmp a, 0
PRG0:CC43  D0 03         bne PRG0_loc_CC48 => TARGET PRG0_loc_CC48"),
    (0xCC45, "\
PRG0:CC45  20 03 B2      jsr PRG0_loc_B203 => TARGET PRG0_loc_B203"),
    (0xCC48, "\
                    PRG0_loc_CC48:
PRG0:CC48  86 0C         st  x, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:CC4A  84 0D         st  y, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:CC4C  C9 FE         cmp a, 0xFE
PRG0:CC4E  D0 05         bne PRG0_loc_CC55 => TARGET PRG0_loc_CC55"),
    (0xCC50, "\
PRG0:CC50  A9 17         li  a, 0x17
PRG0:CC52  4C 66 CC      jmp PRG0_loc_CC66 => TARGET PRG0_loc_CC66"),
    (0xCC55, "\
                    PRG0_loc_CC55:
PRG0:CC55  A0 00         li  y, 0
PRG0:CC57  C9 FF         cmp a, 0xFF
PRG0:CC59  D0 07         bne PRG0_loc_CC62 => TARGET PRG0_loc_CC62"),
    (0xCC5B, "\
PRG0:CC5B  B1 0A         ld  a, [[RAM_loc_000A => READ RAM_loc_000A] + y]
PRG0:CC5D  29 7F         and a, 0x7F
PRG0:CC5F  4C 6C CC      jmp PRG0_loc_CC6C => TARGET PRG0_loc_CC6C"),
    (0xCC62, "\
                    PRG0_loc_CC62:
PRG0:CC62  91 0A         st  a, [[RAM_loc_000A => READ RAM_loc_000A] + y]
PRG0:CC64  29 7F         and a, 0x7F"),
    (0xCC66, "\
                    PRG0_loc_CC66:
PRG0:CC66  C9 0C         cmp a, 12
PRG0:CC68  D0 02         bne PRG0_loc_CC6C => TARGET PRG0_loc_CC6C"),
    (0xCC6A, "\
PRG0:CC6A  A9 00         li  a, 0"),
    (0xCC6C, "\
                    PRG0_loc_CC6C:
PRG0:CC6C  A4 5E         ld  y, [RAM_loc_005E => READ RAM_loc_005E]
PRG0:CC6E  99 2A 05      st  a, [RAM_loc_052A + y]
PRG0:CC71  A9 00         li  a, 0
PRG0:CC73  85 0E         st  a, [RAM_loc_000E => WRITE RAM_loc_000E]
PRG0:CC75  A5 0D         ld  a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:CC77  0A            shl a
PRG0:CC78  0A            shl a
PRG0:CC79  99 3F 05      st  a, [RAM_loc_053F + y]
PRG0:CC7C  0A            shl a
PRG0:CC7D  0A            shl a
PRG0:CC7E  0A            shl a
PRG0:CC7F  26 0E         rol [RAM_loc_000E => READ+WRITE RAM_loc_000E]
PRG0:CC81  0A            shl a
PRG0:CC82  26 0E         rol [RAM_loc_000E => READ+WRITE RAM_loc_000E]
PRG0:CC84  99 15 05      st  a, [RAM_loc_0515 + y]
PRG0:CC87  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CC89  0A            shl a
PRG0:CC8A  19 15 05      or  a, [RAM_loc_0515 + y]
PRG0:CC8D  29 DE         and a, 0xDE
PRG0:CC8F  99 15 05      st  a, [RAM_loc_0515 + y]
PRG0:CC92  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CC94  29 10         and a, 0x10
PRG0:CC96  F0 07         beq PRG0_loc_CC9F => TARGET PRG0_loc_CC9F"),
    (0xCC98, "\
PRG0:CC98  A5 0E         ld  a, [RAM_loc_000E => READ RAM_loc_000E]
PRG0:CC9A  09 04         or  a, 4
PRG0:CC9C  4C A1 CC      jmp PRG0_loc_CCA1 => TARGET PRG0_loc_CCA1"),
    (0xCC9F, "\
                    PRG0_loc_CC9F:
PRG0:CC9F  A5 0E         ld  a, [RAM_loc_000E => READ RAM_loc_000E]"),
    (0xCCA1, "\
                    PRG0_loc_CCA1:
PRG0:CCA1  09 20         or  a, 0x20
PRG0:CCA3  99 00 05      st  a, [RAM_loc_0500 + y]
PRG0:CCA6  BE 2A 05      ld  x, [RAM_loc_052A + y]
PRG0:CCA9  BD D6 87      ld  a, [PRG0_loc_87D6 + x]
PRG0:CCAC  85 0E         st  a, [RAM_loc_000E => WRITE RAM_loc_000E]
PRG0:CCAE  A5 0D         ld  a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:CCB0  29 01         and a, 1
PRG0:CCB2  D0 10         bne PRG0_loc_CCC4 => TARGET PRG0_loc_CCC4"),
    (0xCCB4, "\
PRG0:CCB4  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CCB6  29 01         and a, 1
PRG0:CCB8  D0 05         bne PRG0_loc_CCBF => TARGET PRG0_loc_CCBF"),
    (0xCCBA, "\
PRG0:CCBA  A9 FC         li  a, 0xFC
PRG0:CCBC  4C DD CC      jmp PRG0_loc_CCDD => TARGET PRG0_loc_CCDD"),
    (0xCCBF, "\
                    PRG0_loc_CCBF:
PRG0:CCBF  A9 F3         li  a, 0xF3
PRG0:CCC1  4C D9 CC      jmp PRG0_loc_CCD9 => TARGET PRG0_loc_CCD9"),
    (0xCCC4, "\
                    PRG0_loc_CCC4:
PRG0:CCC4  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CCC6  29 01         and a, 1
PRG0:CCC8  D0 05         bne PRG0_loc_CCCF => TARGET PRG0_loc_CCCF"),
    (0xCCCA, "\
PRG0:CCCA  A9 CF         li  a, 0xCF
PRG0:CCCC  4C D5 CC      jmp PRG0_loc_CCD5 => TARGET PRG0_loc_CCD5"),
    (0xCCCF, "\
                    PRG0_loc_CCCF:
PRG0:CCCF  A9 3F         li  a, 0x3F
PRG0:CCD1  06 0E         shl [RAM_loc_000E => READ+WRITE RAM_loc_000E]
PRG0:CCD3  06 0E         shl [RAM_loc_000E => READ+WRITE RAM_loc_000E]"),
    (0xCCD5, "\
                    PRG0_loc_CCD5:
PRG0:CCD5  06 0E         shl [RAM_loc_000E => READ+WRITE RAM_loc_000E]
PRG0:CCD7  06 0E         shl [RAM_loc_000E => READ+WRITE RAM_loc_000E]"),
    (0xCCD9, "\
                    PRG0_loc_CCD9:
PRG0:CCD9  06 0E         shl [RAM_loc_000E => READ+WRITE RAM_loc_000E]
PRG0:CCDB  06 0E         shl [RAM_loc_000E => READ+WRITE RAM_loc_000E]"),
    (0xCCDD, "\
                    PRG0_loc_CCDD:
PRG0:CCDD  99 54 05      st  a, [RAM_loc_0554 + y]
PRG0:CCE0  A5 0E         ld  a, [RAM_loc_000E => READ RAM_loc_000E]
PRG0:CCE2  99 69 05      st  a, [RAM_loc_0569 + y]
PRG0:CCE5  B9 3F 05      ld  a, [RAM_loc_053F + y]
PRG0:CCE8  29 38         and a, 0x38
PRG0:CCEA  09 C0         or  a, 0xC0
PRG0:CCEC  85 0E         st  a, [RAM_loc_000E => WRITE RAM_loc_000E]
PRG0:CCEE  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CCF0  4A            shr a
PRG0:CCF1  29 07         and a, 7
PRG0:CCF3  05 0E         or  a, [RAM_loc_000E => READ RAM_loc_000E]
PRG0:CCF5  99 3F 05      st  a, [RAM_loc_053F + y]
PRG0:CCF8  C8            inc y
PRG0:CCF9  98            mov a, y
PRG0:CCFA  C9 15         cmp a, 0x15
PRG0:CCFC  90 02         bcc PRG0_loc_CD00 => TARGET PRG0_loc_CD00"),
    (0xCCFE, "\
PRG0:CCFE  A9 00         li  a, 0"),
    (0xCD00, "\
                    PRG0_loc_CD00:
PRG0:CD00  C5 5F         cmp a, [RAM_loc_005F => READ RAM_loc_005F]
PRG0:CD02  F0 FC         beq PRG0_loc_CD00 => TARGET PRG0_loc_CD00"),
    (0xCD04, "\
PRG0:CD04  85 5E         st  a, [RAM_loc_005E => WRITE RAM_loc_005E]
PRG0:CD06  88            dec y
PRG0:CD07  B9 2A 05      ld  a, [RAM_loc_052A + y]
PRG0:CD0A  A6 0C         ld  x, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CD0C  A4 0D         ld  y, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:CD0E  60            rts "),
    (0xCD0F, "\
                    PRG0_loc_CD0F:
PRG0:CD0F  48            psh a
PRG0:CD10  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:CD12  98            mov a, y
PRG0:CD13  48            psh a
PRG0:CD14  8A            mov a, x
PRG0:CD15  48            psh a
PRG0:CD16  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CD18  48            psh a
PRG0:CD19  A9 00         li  a, 0
PRG0:CD1B  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:CD1D  98            mov a, y
PRG0:CD1E  0A            shl a
PRG0:CD1F  0A            shl a
PRG0:CD20  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:CD22  0A            shl a
PRG0:CD23  0A            shl a
PRG0:CD24  0A            shl a
PRG0:CD25  26 0A         rol [RAM_loc_000A => READ+WRITE RAM_loc_000A]
PRG0:CD27  0A            shl a
PRG0:CD28  26 0A         rol [RAM_loc_000A => READ+WRITE RAM_loc_000A]
PRG0:CD2A  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:CD2C  8A            mov a, x
PRG0:CD2D  0A            shl a
PRG0:CD2E  05 0B         or  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:CD30  29 DE         and a, 0xDE
PRG0:CD32  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:CD34  8A            mov a, x
PRG0:CD35  29 10         and a, 0x10
PRG0:CD37  F0 07         beq PRG0_loc_CD40 => TARGET PRG0_loc_CD40"),
    (0xCD39, "\
PRG0:CD39  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CD3B  09 04         or  a, 4
PRG0:CD3D  4C 42 CD      jmp PRG0_loc_CD42 => TARGET PRG0_loc_CD42"),
    (0xCD40, "\
                    PRG0_loc_CD40:
PRG0:CD40  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]"),
    (0xCD42, "\
                    PRG0_loc_CD42:
PRG0:CD42  09 20         or  a, 0x20
PRG0:CD44  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:CD46  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:CD49  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CD4B  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CD4E  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:CD50  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CD53  68            pul a
PRG0:CD54  AA            mov x, a
PRG0:CD55  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:CD58  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CD5B  BD 5A 87      ld  a, [PRG0_loc_875A + x]
PRG0:CD5E  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CD61  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CD63  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CD66  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:CD68  09 20         or  a, 0x20
PRG0:CD6A  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CD6D  BD 1C 87      ld  a, [PRG0_loc_871C + x]
PRG0:CD70  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CD73  BD 98 87      ld  a, [PRG0_loc_8798 + x]
PRG0:CD76  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CD79  BD D6 87      ld  a, [PRG0_loc_87D6 + x]
PRG0:CD7C  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:CD7E  68            pul a
PRG0:CD7F  AA            mov x, a
PRG0:CD80  68            pul a
PRG0:CD81  A8            mov y, a
PRG0:CD82  29 01         and a, 1
PRG0:CD84  D0 0F         bne PRG0_loc_CD95 => TARGET PRG0_loc_CD95"),
    (0xCD86, "\
PRG0:CD86  8A            mov a, x
PRG0:CD87  29 01         and a, 1
PRG0:CD89  D0 05         bne PRG0_loc_CD90 => TARGET PRG0_loc_CD90"),
    (0xCD8B, "\
PRG0:CD8B  A9 FC         li  a, 0xFC
PRG0:CD8D  4C AD CD      jmp PRG0_loc_CDAD => TARGET PRG0_loc_CDAD"),
    (0xCD90, "\
                    PRG0_loc_CD90:
PRG0:CD90  A9 F3         li  a, 0xF3
PRG0:CD92  4C A9 CD      jmp PRG0_loc_CDA9 => TARGET PRG0_loc_CDA9"),
    (0xCD95, "\
                    PRG0_loc_CD95:
PRG0:CD95  8A            mov a, x
PRG0:CD96  29 01         and a, 1
PRG0:CD98  D0 05         bne PRG0_loc_CD9F => TARGET PRG0_loc_CD9F"),
    (0xCD9A, "\
PRG0:CD9A  A9 CF         li  a, 0xCF
PRG0:CD9C  4C A5 CD      jmp PRG0_loc_CDA5 => TARGET PRG0_loc_CDA5"),
    (0xCD9F, "\
                    PRG0_loc_CD9F:
PRG0:CD9F  A9 3F         li  a, 0x3F
PRG0:CDA1  06 0B         shl [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:CDA3  06 0B         shl [RAM_loc_000B => READ+WRITE RAM_loc_000B]"),
    (0xCDA5, "\
                    PRG0_loc_CDA5:
PRG0:CDA5  06 0B         shl [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:CDA7  06 0B         shl [RAM_loc_000B => READ+WRITE RAM_loc_000B]"),
    (0xCDA9, "\
                    PRG0_loc_CDA9:
PRG0:CDA9  06 0B         shl [RAM_loc_000B => READ+WRITE RAM_loc_000B]
PRG0:CDAB  06 0B         shl [RAM_loc_000B => READ+WRITE RAM_loc_000B]"),
    (0xCDAD, "\
                    PRG0_loc_CDAD:
PRG0:CDAD  85 0D         st  a, [RAM_loc_000D => WRITE RAM_loc_000D]
PRG0:CDAF  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CDB1  29 38         and a, 0x38
PRG0:CDB3  09 C0         or  a, 0xC0
PRG0:CDB5  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:CDB7  8A            mov a, x
PRG0:CDB8  4A            shr a
PRG0:CDB9  29 07         and a, 7
PRG0:CDBB  05 0C         or  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CDBD  85 0C         st  a, [RAM_loc_000C => WRITE RAM_loc_000C]
PRG0:CDBF  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CDC1  09 03         or  a, 3
PRG0:CDC3  85 0A         st  a, [RAM_loc_000A => WRITE RAM_loc_000A]
PRG0:CDC5  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CDC8  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CDCA  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CDCD  AD 07 20      ld  a, [PPU_DATA => READ PPU_DATA]
PRG0:CDD0  AD 07 20      ld  a, [PPU_DATA => READ PPU_DATA]
PRG0:CDD3  25 0D         and a, [RAM_loc_000D => READ RAM_loc_000D]
PRG0:CDD5  05 0B         or  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:CDD7  85 0B         st  a, [RAM_loc_000B => WRITE RAM_loc_000B]
PRG0:CDD9  A5 0A         ld  a, [RAM_loc_000A => READ RAM_loc_000A]
PRG0:CDDB  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CDDE  A5 0C         ld  a, [RAM_loc_000C => READ RAM_loc_000C]
PRG0:CDE0  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CDE3  A5 0B         ld  a, [RAM_loc_000B => READ RAM_loc_000B]
PRG0:CDE5  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CDE8  68            pul a
PRG0:CDE9  60            rts "),
    (0xCDEA, "\
                    PRG0_loc_CDEA:
PRG0:CDEA  A2 00         li  x, 0"),
    (0xCDEC, "\
                    PRG0_loc_CDEC:
PRG0:CDEC  8A            mov a, x
PRG0:CDED  20 14 CE      jsr PRG0_loc_CE14 => TARGET PRG0_loc_CE14"),
    (0xCDF0, "\
PRG0:CDF0  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:CDF2  18            clr c
PRG0:CDF3  69 04         adc a, 4
PRG0:CDF5  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:CDF7  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:CDF9  69 00         adc a, 0
PRG0:CDFB  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]
PRG0:CDFD  E8            inc x
PRG0:CDFE  E0 04         cmp x, 4
PRG0:CE00  D0 0D         bne PRG0_loc_CE0F => TARGET PRG0_loc_CE0F"),
    (0xCE02, "\
PRG0:CE02  A5 06         ld  a, [RAM_loc_0006 => READ RAM_loc_0006]
PRG0:CE04  38            set c
PRG0:CE05  E9 10         sbc a, 0x10
PRG0:CE07  85 06         st  a, [RAM_loc_0006 => WRITE RAM_loc_0006]
PRG0:CE09  A5 07         ld  a, [RAM_loc_0007 => READ RAM_loc_0007]
PRG0:CE0B  E9 00         sbc a, 0
PRG0:CE0D  85 07         st  a, [RAM_loc_0007 => WRITE RAM_loc_0007]"),
    (0xCE0F, "\
                    PRG0_loc_CE0F:
PRG0:CE0F  E0 08         cmp x, 8
PRG0:CE11  90 D9         bcc PRG0_loc_CDEC => TARGET PRG0_loc_CDEC"),
    (0xCE13, "\
PRG0:CE13  60            rts "),
    (0xCE14, "\
                    PRG0_loc_CE14:
PRG0:CE14  48            psh a
PRG0:CE15  0A            shl a
PRG0:CE16  0A            shl a
PRG0:CE17  85 08         st  a, [RAM_loc_0008 => WRITE RAM_loc_0008]
PRG0:CE19  98            mov a, y
PRG0:CE1A  48            psh a
PRG0:CE1B  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:CE1E  A9 3F         li  a, 0x3F
PRG0:CE20  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CE23  A5 08         ld  a, [RAM_loc_0008 => READ RAM_loc_0008]
PRG0:CE25  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:CE28  A0 00         li  y, 0"),
    (0xCE2A, "\
                    PRG0_loc_CE2A:
PRG0:CE2A  B1 06         ld  a, [[RAM_loc_0006 => READ RAM_loc_0006] + y]
PRG0:CE2C  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:CE2F  C8            inc y
PRG0:CE30  C0 04         cmp y, 4
PRG0:CE32  90 F6         bcc PRG0_loc_CE2A => TARGET PRG0_loc_CE2A"),
    (0xCE34, "\
PRG0:CE34  68            pul a
PRG0:CE35  A8            mov y, a
PRG0:CE36  68            pul a
PRG0:CE37  60            rts "),
    (0xCE38, "\
                    PRG0_loc_CE38:
PRG0:CE38  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xCE3A, "\
                    PRG0_loc_CE3A:
PRG0:CE3A  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:CE3C  F0 FC         beq PRG0_loc_CE3A => TARGET PRG0_loc_CE3A"),
    (0xCE3E, "\
                    PRG0_loc_CE3E:
PRG0:CE3E  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:CE40  D0 05         bne PRG0_loc_CE47 => TARGET PRG0_loc_CE47"),
    (0xCE42, "\
PRG0:CE42  A5 92         ld  a, [RAM_loc_0092 => READ RAM_loc_0092]
PRG0:CE44  D0 01         bne PRG0_loc_CE47 => TARGET PRG0_loc_CE47"),
    (0xCE46, "\
PRG0:CE46  60            rts "),
    (0xCE47, "\
                    PRG0_loc_CE47:
PRG0:CE47  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:CE49  D0 02         bne PRG0_loc_CE4D => TARGET PRG0_loc_CE4D"),
    (0xCE4B, "\
PRG0:CE4B  C6 92         dec [RAM_loc_0092 => READ+WRITE RAM_loc_0092]"),
    (0xCE4D, "\
                    PRG0_loc_CE4D:
PRG0:CE4D  C6 41         dec [RAM_loc_0041 => READ+WRITE RAM_loc_0041]
PRG0:CE4F  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:CE51  29 01         and a, 1
PRG0:CE53  D0 03         bne PRG0_loc_CE58 => TARGET PRG0_loc_CE58"),
    (0xCE55, "\
PRG0:CE55  20 59 A7      jsr PRG0_loc_A759 => TARGET PRG0_loc_A759"),
    (0xCE58, "\
                    PRG0_loc_CE58:
PRG0:CE58  20 FB CF      jsr PRG0_loc_CFFB => TARGET PRG0_loc_CFFB"),
    (0xCE5B, "\
PRG0:CE5B  A0 04         li  y, 4
PRG0:CE5D  20 F8 CE      jsr PRG0_loc_CEF8 => TARGET PRG0_loc_CEF8"),
    (0xCE60, "\
PRG0:CE60  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xCE63, "\
PRG0:CE63  A2 01         li  x, 1"),
    (0xCE65, "\
                    PRG0_loc_CE65:
PRG0:CE65  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xCE67, "\
                    PRG0_loc_CE67:
PRG0:CE67  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:CE69  F0 FC         beq PRG0_loc_CE67 => TARGET PRG0_loc_CE67"),
    (0xCE6B, "\
PRG0:CE6B  CA            dec x
PRG0:CE6C  D0 F7         bne PRG0_loc_CE65 => TARGET PRG0_loc_CE65"),
    (0xCE6E, "\
PRG0:CE6E  4C 3E CE      jmp PRG0_loc_CE3E => TARGET PRG0_loc_CE3E"),
    (0xCE71, "\
                    PRG0_loc_CE71:
PRG0:CE71  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xCE73, "\
                    PRG0_loc_CE73:
PRG0:CE73  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:CE75  F0 FC         beq PRG0_loc_CE73 => TARGET PRG0_loc_CE73"),
    (0xCE77, "\
                    PRG0_loc_CE77:
PRG0:CE77  A5 3E         ld  a, [RAM_loc_003E => READ RAM_loc_003E]
PRG0:CE79  D0 01         bne PRG0_loc_CE7C => TARGET PRG0_loc_CE7C"),
    (0xCE7B, "\
PRG0:CE7B  60            rts "),
    (0xCE7C, "\
                    PRG0_loc_CE7C:
PRG0:CE7C  C6 3E         dec [RAM_loc_003E => READ+WRITE RAM_loc_003E]
PRG0:CE7E  20 6D A7      jsr PRG0_loc_A76D => TARGET PRG0_loc_A76D"),
    (0xCE81, "\
PRG0:CE81  20 C0 CF      jsr PRG0_loc_CFC0 => TARGET PRG0_loc_CFC0"),
    (0xCE84, "\
PRG0:CE84  A0 08         li  y, 8
PRG0:CE86  20 F8 CE      jsr PRG0_loc_CEF8 => TARGET PRG0_loc_CEF8"),
    (0xCE89, "\
PRG0:CE89  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xCE8C, "\
PRG0:CE8C  A9 01         li  a, 1
PRG0:CE8E  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xCE91, "\
PRG0:CE91  4C 77 CE      jmp PRG0_loc_CE77 => TARGET PRG0_loc_CE77"),
    (0xCE94, "\
                    PRG0_loc_CE94:
PRG0:CE94  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xCE96, "\
                    PRG0_loc_CE96:
PRG0:CE96  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:CE98  F0 FC         beq PRG0_loc_CE96 => TARGET PRG0_loc_CE96"),
    (0xCE9A, "\
                    PRG0_loc_CE9A:
PRG0:CE9A  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:CE9C  B5 2C         ld  a, [RAM_loc_002C + x]
PRG0:CE9E  D0 01         bne PRG0_loc_CEA1 => TARGET PRG0_loc_CEA1"),
    (0xCEA0, "\
PRG0:CEA0  60            rts "),
    (0xCEA1, "\
                    PRG0_loc_CEA1:
PRG0:CEA1  D6 2C         dec [RAM_loc_002C + x]
PRG0:CEA3  20 91 A6      jsr PRG0_loc_A691 => TARGET PRG0_loc_A691"),
    (0xCEA6, "\
PRG0:CEA6  20 9A CF      jsr PRG0_loc_CF9A => TARGET PRG0_loc_CF9A"),
    (0xCEA9, "\
PRG0:CEA9  A0 2C         li  y, 0x2C
PRG0:CEAB  20 F8 CE      jsr PRG0_loc_CEF8 => TARGET PRG0_loc_CEF8"),
    (0xCEAE, "\
PRG0:CEAE  A0 2C         li  y, 0x2C
PRG0:CEB0  20 F8 CE      jsr PRG0_loc_CEF8 => TARGET PRG0_loc_CEF8"),
    (0xCEB3, "\
PRG0:CEB3  20 83 CF      jsr PRG0_loc_CF83 => TARGET PRG0_loc_CF83"),
    (0xCEB6, "\
PRG0:CEB6  A9 05         li  a, 5
PRG0:CEB8  20 65 D1      jsr PRG0_loc_D165 => TARGET PRG0_loc_D165"),
    (0xCEBB, "\
PRG0:CEBB  4C 9A CE      jmp PRG0_loc_CE9A => TARGET PRG0_loc_CE9A"),
    (0xCEBE, "\
                    PRG0_loc_CEBE:
PRG0:CEBE  A2 2E         li  x, 0x2E
PRG0:CEC0  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:CEC2  F0 02         beq PRG0_loc_CEC6 => TARGET PRG0_loc_CEC6"),
    (0xCEC4, "\
PRG0:CEC4  A2 36         li  x, 0x36"),
    (0xCEC6, "\
                    PRG0_loc_CEC6:
PRG0:CEC6  8A            mov a, x
PRG0:CEC7  48            psh a
PRG0:CEC8  A0 00         li  y, 0"),
    (0xCECA, "\
                    PRG0_loc_CECA:
PRG0:CECA  B9 20 00      ld  a, [RAM_loc_0020 + y]
PRG0:CECD  D5 00         cmp a, [RAM_loc_0000 + x]
PRG0:CECF  90 08         bcc PRG0_loc_CED9 => TARGET PRG0_loc_CED9"),
    (0xCED1, "\
PRG0:CED1  C8            inc y
PRG0:CED2  E8            inc x
PRG0:CED3  C0 07         cmp y, 7
PRG0:CED5  90 F3         bcc PRG0_loc_CECA => TARGET PRG0_loc_CECA"),
    (0xCED7, "\
PRG0:CED7  68            pul a
PRG0:CED8  60            rts "),
    (0xCED9, "\
                    PRG0_loc_CED9:
PRG0:CED9  68            pul a
PRG0:CEDA  AA            mov x, a
PRG0:CEDB  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:CEDD  85 20         st  a, [RAM_loc_0020 => WRITE RAM_loc_0020]
PRG0:CEDF  B5 01         ld  a, [RAM_loc_0001 + x]
PRG0:CEE1  85 21         st  a, [RAM_loc_0021 => WRITE RAM_loc_0021]
PRG0:CEE3  B5 02         ld  a, [RAM_loc_0002 + x]
PRG0:CEE5  85 22         st  a, [RAM_loc_0022 => WRITE RAM_loc_0022]
PRG0:CEE7  B5 03         ld  a, [RAM_loc_0003 + x]
PRG0:CEE9  85 23         st  a, [RAM_loc_0023 => WRITE RAM_loc_0023]
PRG0:CEEB  B5 04         ld  a, [RAM_loc_0004 + x]
PRG0:CEED  85 24         st  a, [RAM_loc_0024 => WRITE RAM_loc_0024]
PRG0:CEEF  B5 05         ld  a, [RAM_loc_0005 + x]
PRG0:CEF1  85 25         st  a, [RAM_loc_0025 => WRITE RAM_loc_0025]
PRG0:CEF3  B5 06         ld  a, [RAM_loc_0006 + x]
PRG0:CEF5  85 26         st  a, [RAM_loc_0026 => WRITE RAM_loc_0026]
PRG0:CEF7  60            rts "),
    (0xCEF8, "\
                    PRG0_loc_CEF8:
PRG0:CEF8  A2 2E         li  x, 0x2E
PRG0:CEFA  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:CEFC  F0 02         beq PRG0_loc_CF00 => TARGET PRG0_loc_CF00"),
    (0xCEFE, "\
PRG0:CEFE  A2 36         li  x, 0x36"),
    (0xCF00, "\
                    PRG0_loc_CF00:
PRG0:CF00  18            clr c
PRG0:CF01  B5 06         ld  a, [RAM_loc_0006 + x]
PRG0:CF03  79 39 84      adc a, [PRG0_loc_8439 + y]
PRG0:CF06  C9 0A         cmp a, 10
PRG0:CF08  90 02         bcc PRG0_loc_CF0C => TARGET PRG0_loc_CF0C"),
    (0xCF0A, "\
PRG0:CF0A  E9 0A         sbc a, 10"),
    (0xCF0C, "\
                    PRG0_loc_CF0C:
PRG0:CF0C  95 06         st  a, [RAM_loc_0006 + x]
PRG0:CF0E  B5 05         ld  a, [RAM_loc_0005 + x]
PRG0:CF10  79 38 84      adc a, [PRG0_loc_8438 + y]
PRG0:CF13  C9 0A         cmp a, 10
PRG0:CF15  90 02         bcc PRG0_loc_CF19 => TARGET PRG0_loc_CF19"),
    (0xCF17, "\
PRG0:CF17  E9 0A         sbc a, 10"),
    (0xCF19, "\
                    PRG0_loc_CF19:
PRG0:CF19  95 05         st  a, [RAM_loc_0005 + x]
PRG0:CF1B  B5 04         ld  a, [RAM_loc_0004 + x]
PRG0:CF1D  79 37 84      adc a, [PRG0_loc_8437 + y]
PRG0:CF20  C9 0A         cmp a, 10
PRG0:CF22  90 02         bcc PRG0_loc_CF26 => TARGET PRG0_loc_CF26"),
    (0xCF24, "\
PRG0:CF24  E9 0A         sbc a, 10"),
    (0xCF26, "\
                    PRG0_loc_CF26:
PRG0:CF26  95 04         st  a, [RAM_loc_0004 + x]
PRG0:CF28  B5 03         ld  a, [RAM_loc_0003 + x]
PRG0:CF2A  79 36 84      adc a, [PRG0_loc_8436 + y]
PRG0:CF2D  C9 0A         cmp a, 10
PRG0:CF2F  90 02         bcc PRG0_loc_CF33 => TARGET PRG0_loc_CF33"),
    (0xCF31, "\
PRG0:CF31  E9 0A         sbc a, 10"),
    (0xCF33, "\
                    PRG0_loc_CF33:
PRG0:CF33  95 03         st  a, [RAM_loc_0003 + x]
PRG0:CF35  B5 02         ld  a, [RAM_loc_0002 + x]
PRG0:CF37  69 00         adc a, 0
PRG0:CF39  C9 0A         cmp a, 10
PRG0:CF3B  90 02         bcc PRG0_loc_CF3F => TARGET PRG0_loc_CF3F"),
    (0xCF3D, "\
PRG0:CF3D  E9 0A         sbc a, 10"),
    (0xCF3F, "\
                    PRG0_loc_CF3F:
PRG0:CF3F  95 02         st  a, [RAM_loc_0002 + x]
PRG0:CF41  B5 01         ld  a, [RAM_loc_0001 + x]
PRG0:CF43  69 00         adc a, 0
PRG0:CF45  C9 0A         cmp a, 10
PRG0:CF47  90 02         bcc PRG0_loc_CF4B => TARGET PRG0_loc_CF4B"),
    (0xCF49, "\
PRG0:CF49  E9 0A         sbc a, 10"),
    (0xCF4B, "\
                    PRG0_loc_CF4B:
PRG0:CF4B  95 01         st  a, [RAM_loc_0001 + x]
PRG0:CF4D  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:CF4F  69 00         adc a, 0
PRG0:CF51  C9 0A         cmp a, 10
PRG0:CF53  90 0E         bcc PRG0_loc_CF63 => TARGET PRG0_loc_CF63"),
    (0xCF55, "\
PRG0:CF55  A9 09         li  a, 9
PRG0:CF57  95 06         st  a, [RAM_loc_0006 + x]
PRG0:CF59  95 05         st  a, [RAM_loc_0005 + x]
PRG0:CF5B  95 04         st  a, [RAM_loc_0004 + x]
PRG0:CF5D  95 03         st  a, [RAM_loc_0003 + x]
PRG0:CF5F  95 02         st  a, [RAM_loc_0002 + x]
PRG0:CF61  95 01         st  a, [RAM_loc_0001 + x]"),
    (0xCF63, "\
                    PRG0_loc_CF63:
PRG0:CF63  95 00         st  a, [RAM_loc_0000 + x]
PRG0:CF65  60            rts "),
    (0xCF66, "\
                    PRG0_loc_CF66:
PRG0:CF66  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:CF68  85 61         st  a, [RAM_loc_0061 => WRITE RAM_loc_0061]
PRG0:CF6A  B5 01         ld  a, [RAM_loc_0001 + x]
PRG0:CF6C  85 62         st  a, [RAM_loc_0062 => WRITE RAM_loc_0062]
PRG0:CF6E  B5 02         ld  a, [RAM_loc_0002 + x]
PRG0:CF70  85 63         st  a, [RAM_loc_0063 => WRITE RAM_loc_0063]
PRG0:CF72  B5 03         ld  a, [RAM_loc_0003 + x]
PRG0:CF74  85 64         st  a, [RAM_loc_0064 => WRITE RAM_loc_0064]
PRG0:CF76  B5 04         ld  a, [RAM_loc_0004 + x]
PRG0:CF78  85 65         st  a, [RAM_loc_0065 => WRITE RAM_loc_0065]
PRG0:CF7A  B5 05         ld  a, [RAM_loc_0005 + x]
PRG0:CF7C  85 66         st  a, [RAM_loc_0066 => WRITE RAM_loc_0066]
PRG0:CF7E  B5 06         ld  a, [RAM_loc_0006 + x]
PRG0:CF80  85 67         st  a, [RAM_loc_0067 => WRITE RAM_loc_0067]
PRG0:CF82  60            rts "),
    (0xCF83, "\
                    PRG0_loc_CF83:
PRG0:CF83  A2 2E         li  x, 0x2E
PRG0:CF85  A5 29         ld  a, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:CF87  F0 02         beq PRG0_loc_CF8B => TARGET PRG0_loc_CF8B"),
    (0xCF89, "\
PRG0:CF89  A2 36         li  x, 0x36"),
    (0xCF8B, "\
                    PRG0_loc_CF8B:
PRG0:CF8B  20 66 CF      jsr PRG0_loc_CF66 => TARGET PRG0_loc_CF66"),
    (0xCF8E, "\
PRG0:CF8E  A0 07         li  y, 7
PRG0:CF90  A2 61         li  x, 0x61
PRG0:CF92  20 9A D0      jsr PRG0_loc_D09A => TARGET PRG0_loc_D09A"),
    (0xCF95, "\
PRG0:CF95  A9 61         li  a, 0x61
PRG0:CF97  85 60         st  a, [RAM_loc_0060 => WRITE RAM_loc_0060]
PRG0:CF99  60            rts "),
    (0xCF9A, "\
                    PRG0_loc_CF9A:
PRG0:CF9A  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:CF9C  B5 2C         ld  a, [RAM_loc_002C + x]
PRG0:CF9E  A2 6A         li  x, 0x6A
PRG0:CFA0  20 D5 D0      jsr PRG0_loc_D0D5 => TARGET PRG0_loc_D0D5"),
    (0xCFA3, "\
PRG0:CFA3  A0 03         li  y, 3
PRG0:CFA5  20 9A D0      jsr PRG0_loc_D09A => TARGET PRG0_loc_D09A"),
    (0xCFA8, "\
PRG0:CFA8  A9 6A         li  a, 0x6A
PRG0:CFAA  85 69         st  a, [RAM_loc_0069 => WRITE RAM_loc_0069]
PRG0:CFAC  60            rts "),
    (0xCFAD, "\
                    PRG0_loc_CFAD:
PRG0:CFAD  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:CFAF  B5 2A         ld  a, [RAM_loc_002A + x]
PRG0:CFB1  A2 6E         li  x, 0x6E
PRG0:CFB3  20 D5 D0      jsr PRG0_loc_D0D5 => TARGET PRG0_loc_D0D5"),
    (0xCFB6, "\
PRG0:CFB6  A0 03         li  y, 3
PRG0:CFB8  20 9A D0      jsr PRG0_loc_D09A => TARGET PRG0_loc_D09A"),
    (0xCFBB, "\
PRG0:CFBB  A9 6E         li  a, 0x6E
PRG0:CFBD  85 6D         st  a, [RAM_loc_006D => WRITE RAM_loc_006D]
PRG0:CFBF  60            rts "),
    (0xCFC0, "\
                    PRG0_loc_CFC0:
PRG0:CFC0  A5 3E         ld  a, [RAM_loc_003E => READ RAM_loc_003E]
PRG0:CFC2  A2 72         li  x, 0x72
PRG0:CFC4  20 D5 D0      jsr PRG0_loc_D0D5 => TARGET PRG0_loc_D0D5"),
    (0xCFC7, "\
PRG0:CFC7  A0 03         li  y, 3
PRG0:CFC9  20 9A D0      jsr PRG0_loc_D09A => TARGET PRG0_loc_D09A"),
    (0xCFCC, "\
PRG0:CFCC  A9 72         li  a, 0x72
PRG0:CFCE  85 71         st  a, [RAM_loc_0071 => WRITE RAM_loc_0071]
PRG0:CFD0  60            rts "),
    (0xCFD1, "\
                    PRG0_loc_CFD1:
PRG0:CFD1  A5 3F         ld  a, [RAM_loc_003F => READ RAM_loc_003F]
PRG0:CFD3  A2 76         li  x, 0x76
PRG0:CFD5  20 D5 D0      jsr PRG0_loc_D0D5 => TARGET PRG0_loc_D0D5"),
    (0xCFD8, "\
PRG0:CFD8  A0 03         li  y, 3
PRG0:CFDA  20 9A D0      jsr PRG0_loc_D09A => TARGET PRG0_loc_D09A"),
    (0xCFDD, "\
PRG0:CFDD  A9 2B         li  a, 0x2B
PRG0:CFDF  95 00         st  a, [RAM_loc_0000 + x]
PRG0:CFE1  E8            inc x
PRG0:CFE2  A5 40         ld  a, [RAM_loc_0040 => READ RAM_loc_0040]
PRG0:CFE4  20 D5 D0      jsr PRG0_loc_D0D5 => TARGET PRG0_loc_D0D5"),
    (0xCFE7, "\
PRG0:CFE7  A0 03         li  y, 3
PRG0:CFE9  20 9A D0      jsr PRG0_loc_D09A => TARGET PRG0_loc_D09A"),
    (0xCFEC, "\
                    PRG0_loc_CFEC:
PRG0:CFEC  E0 7D         cmp x, 0x7D
PRG0:CFEE  F0 06         beq PRG0_loc_CFF6 => TARGET PRG0_loc_CFF6"),
    (0xCFF0, "\
PRG0:CFF0  95 00         st  a, [RAM_loc_0000 + x]
PRG0:CFF2  E8            inc x
PRG0:CFF3  4C EC CF      jmp PRG0_loc_CFEC => TARGET PRG0_loc_CFEC"),
    (0xCFF6, "\
                    PRG0_loc_CFF6:
PRG0:CFF6  A9 76         li  a, 0x76
PRG0:CFF8  85 75         st  a, [RAM_loc_0075 => WRITE RAM_loc_0075]
PRG0:CFFA  60            rts "),
    (0xCFFB, "\
                    PRG0_loc_CFFB:
PRG0:CFFB  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:CFFD  85 90         st  a, [RAM_loc_0090 => WRITE RAM_loc_0090]
PRG0:CFFF  A5 92         ld  a, [RAM_loc_0092 => READ RAM_loc_0092]
PRG0:D001  85 91         st  a, [RAM_loc_0091 => WRITE RAM_loc_0091]
PRG0:D003  A2 7E         li  x, 0x7E
PRG0:D005  A0 00         li  y, 0"),
    (0xD007, "\
                    PRG0_loc_D007:
PRG0:D007  A5 90         ld  a, [RAM_loc_0090 => READ RAM_loc_0090]
PRG0:D009  38            set c
PRG0:D00A  E9 64         sbc a, 0x64
PRG0:D00C  85 90         st  a, [RAM_loc_0090 => WRITE RAM_loc_0090]
PRG0:D00E  A5 91         ld  a, [RAM_loc_0091 => READ RAM_loc_0091]
PRG0:D010  E9 00         sbc a, 0
PRG0:D012  90 06         bcc PRG0_loc_D01A => TARGET PRG0_loc_D01A"),
    (0xD014, "\
PRG0:D014  85 91         st  a, [RAM_loc_0091 => WRITE RAM_loc_0091]
PRG0:D016  C8            inc y
PRG0:D017  4C 07 D0      jmp PRG0_loc_D007 => TARGET PRG0_loc_D007"),
    (0xD01A, "\
                    PRG0_loc_D01A:
PRG0:D01A  A5 90         ld  a, [RAM_loc_0090 => READ RAM_loc_0090]
PRG0:D01C  18            clr c
PRG0:D01D  69 64         adc a, 0x64
PRG0:D01F  94 00         st  y, [RAM_loc_0000 => WRITE RAM_loc_007E + x]
PRG0:D021  E8            inc x
PRG0:D022  A0 00         li  y, 0
PRG0:D024  38            set c"),
    (0xD025, "\
                    PRG0_loc_D025:
PRG0:D025  E9 0A         sbc a, 10
PRG0:D027  90 04         bcc PRG0_loc_D02D => TARGET PRG0_loc_D02D"),
    (0xD029, "\
PRG0:D029  C8            inc y
PRG0:D02A  4C 25 D0      jmp PRG0_loc_D025 => TARGET PRG0_loc_D025"),
    (0xD02D, "\
                    PRG0_loc_D02D:
PRG0:D02D  69 0A         adc a, 10
PRG0:D02F  94 00         st  y, [RAM_loc_0000 => WRITE RAM_loc_007F + x]
PRG0:D031  E8            inc x
PRG0:D032  95 00         st  a, [RAM_loc_0000 => WRITE RAM_loc_0080 + x]
PRG0:D034  CA            dec x
PRG0:D035  CA            dec x
PRG0:D036  A0 03         li  y, 3
PRG0:D038  20 C7 D0      jsr PRG0_loc_D0C7 => TARGET PRG0_loc_D0C7"),
    (0xD03B, "\
PRG0:D03B  A9 7E         li  a, 0x7E
PRG0:D03D  85 7D         st  a, [RAM_loc_007D => WRITE RAM_loc_007D]
PRG0:D03F  60            rts "),
    (0xD040, "\
                    PRG0_loc_D040:
PRG0:D040  48            psh a
PRG0:D041  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:D044  A9 20         li  a, 0x20
PRG0:D046  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D049  68            pul a
PRG0:D04A  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]"),
    (0xD04D, "\
                    PRG0_loc_D04D:
PRG0:D04D  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:D04F  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D052  E8            inc x
PRG0:D053  88            dec y
PRG0:D054  D0 F7         bne PRG0_loc_D04D => TARGET PRG0_loc_D04D"),
    (0xD056, "\
PRG0:D056  60            rts "),
    (0xD057, "\
                    PRG0_loc_D057:
PRG0:D057  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:D05A  A9 20         li  a, 0x20
PRG0:D05C  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D05F  98            mov a, y
PRG0:D060  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D063  8E 07 20      st  x, [PPU_DATA => WRITE PPU_DATA]
PRG0:D066  60            rts "),
    (0xD067, "\
                    PRG0_loc_D067:
PRG0:D067  48            psh a
PRG0:D068  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:D06B  8E 06 20      st  x, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D06E  8C 06 20      st  y, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D071  68            pul a
PRG0:D072  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D075  60            rts "),
    (0xD076, "\
                    PRG0_loc_D076:
PRG0:D076  86 91         st  x, [RAM_loc_0091 => WRITE RAM_loc_0091]
PRG0:D078  84 90         st  y, [RAM_loc_0090 => WRITE RAM_loc_0090]
PRG0:D07A  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:D07D  A0 01         li  y, 1
PRG0:D07F  B1 90         ld  a, [[RAM_loc_0090 => READ RAM_loc_0090] + y]
PRG0:D081  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D084  88            dec y
PRG0:D085  B1 90         ld  a, [[RAM_loc_0090 => READ RAM_loc_0090] + y]
PRG0:D087  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D08A  A0 02         li  y, 2"),
    (0xD08C, "\
                    PRG0_loc_D08C:
PRG0:D08C  B1 90         ld  a, [[RAM_loc_0090 => READ RAM_loc_0090] + y]
PRG0:D08E  C9 FF         cmp a, 0xFF
PRG0:D090  F0 07         beq PRG0_loc_D099 => TARGET PRG0_loc_D099"),
    (0xD092, "\
PRG0:D092  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D095  C8            inc y
PRG0:D096  4C 8C D0      jmp PRG0_loc_D08C => TARGET PRG0_loc_D08C"),
    (0xD099, "\
                    PRG0_loc_D099:
PRG0:D099  60            rts "),
    (0xD09A, "\
                    PRG0_loc_D09A:
PRG0:D09A  88            dec y
PRG0:D09B  86 90         st  x, [RAM_loc_0090 => WRITE RAM_loc_0090]"),
    (0xD09D, "\
                    PRG0_loc_D09D:
PRG0:D09D  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:D09F  D0 04         bne PRG0_loc_D0A5 => TARGET PRG0_loc_D0A5"),
    (0xD0A1, "\
PRG0:D0A1  E8            inc x
PRG0:D0A2  88            dec y
PRG0:D0A3  D0 F8         bne PRG0_loc_D09D => TARGET PRG0_loc_D09D"),
    (0xD0A5, "\
                    PRG0_loc_D0A5:
PRG0:D0A5  C8            inc y"),
    (0xD0A6, "\
                    PRG0_loc_D0A6:
PRG0:D0A6  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:D0A8  E8            inc x
PRG0:D0A9  86 91         st  x, [RAM_loc_0091 => WRITE RAM_loc_0091]
PRG0:D0AB  A6 90         ld  x, [RAM_loc_0090 => READ RAM_loc_0090]
PRG0:D0AD  95 00         st  a, [RAM_loc_0000 + x]
PRG0:D0AF  E6 90         inc [RAM_loc_0090 => READ+WRITE RAM_loc_0090]
PRG0:D0B1  A6 91         ld  x, [RAM_loc_0091 => READ RAM_loc_0091]
PRG0:D0B3  88            dec y
PRG0:D0B4  D0 F0         bne PRG0_loc_D0A6 => TARGET PRG0_loc_D0A6"),
    (0xD0B6, "\
PRG0:D0B6  A9 FA         li  a, 0xFA
PRG0:D0B8  A6 90         ld  x, [RAM_loc_0090 => READ RAM_loc_0090]"),
    (0xD0BA, "\
                    PRG0_loc_D0BA:
PRG0:D0BA  E4 91         cmp x, [RAM_loc_0091 => READ RAM_loc_0091]
PRG0:D0BC  F0 06         beq PRG0_loc_D0C4 => TARGET PRG0_loc_D0C4"),
    (0xD0BE, "\
PRG0:D0BE  95 00         st  a, [RAM_loc_0000 + x]
PRG0:D0C0  E8            inc x
PRG0:D0C1  4C BA D0      jmp PRG0_loc_D0BA => TARGET PRG0_loc_D0BA"),
    (0xD0C4, "\
                    PRG0_loc_D0C4:
PRG0:D0C4  A6 90         ld  x, [RAM_loc_0090 => READ RAM_loc_0090]
PRG0:D0C6  60            rts "),
    (0xD0C7, "\
                    PRG0_loc_D0C7:
PRG0:D0C7  88            dec y"),
    (0xD0C8, "\
                    PRG0_loc_D0C8:
PRG0:D0C8  B5 00         ld  a, [RAM_loc_0000 + x]
PRG0:D0CA  D0 08         bne PRG0_loc_D0D4 => TARGET PRG0_loc_D0D4"),
    (0xD0CC, "\
PRG0:D0CC  A9 FA         li  a, 0xFA
PRG0:D0CE  95 00         st  a, [RAM_loc_0000 + x]
PRG0:D0D0  E8            inc x
PRG0:D0D1  88            dec y
PRG0:D0D2  D0 F4         bne PRG0_loc_D0C8 => TARGET PRG0_loc_D0C8"),
    (0xD0D4, "\
                    PRG0_loc_D0D4:
PRG0:D0D4  60            rts "),
    (0xD0D5, "\
                    PRG0_loc_D0D5:
PRG0:D0D5  A0 00         li  y, 0
PRG0:D0D7  38            set c"),
    (0xD0D8, "\
                    PRG0_loc_D0D8:
PRG0:D0D8  E9 64         sbc a, 0x64
PRG0:D0DA  90 04         bcc PRG0_loc_D0E0 => TARGET PRG0_loc_D0E0"),
    (0xD0DC, "\
PRG0:D0DC  C8            inc y
PRG0:D0DD  4C D8 D0      jmp PRG0_loc_D0D8 => TARGET PRG0_loc_D0D8"),
    (0xD0E0, "\
                    PRG0_loc_D0E0:
PRG0:D0E0  69 64         adc a, 0x64
PRG0:D0E2  94 00         st  y, [RAM_loc_0000 + x]
PRG0:D0E4  E8            inc x
PRG0:D0E5  A0 00         li  y, 0
PRG0:D0E7  38            set c"),
    (0xD0E8, "\
                    PRG0_loc_D0E8:
PRG0:D0E8  E9 0A         sbc a, 10
PRG0:D0EA  90 04         bcc PRG0_loc_D0F0 => TARGET PRG0_loc_D0F0"),
    (0xD0EC, "\
PRG0:D0EC  C8            inc y
PRG0:D0ED  4C E8 D0      jmp PRG0_loc_D0E8 => TARGET PRG0_loc_D0E8"),
    (0xD0F0, "\
                    PRG0_loc_D0F0:
PRG0:D0F0  69 0A         adc a, 10
PRG0:D0F2  94 00         st  y, [RAM_loc_0000 + x]
PRG0:D0F4  E8            inc x
PRG0:D0F5  95 00         st  a, [RAM_loc_0000 + x]
PRG0:D0F7  CA            dec x
PRG0:D0F8  CA            dec x
PRG0:D0F9  60            rts "),
    (0xD0FA, "\
                    PRG0_loc_D0FA:
PRG0:D0FA  A4 16         ld  y, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:D0FC  A9 01         li  a, 1
PRG0:D0FE  8D 16 40      st  a, [JOYPAD_PORT1 => WRITE JOYPAD_PORT1]
PRG0:D101  A9 00         li  a, 0
PRG0:D103  8D 16 40      st  a, [JOYPAD_PORT1 => WRITE JOYPAD_PORT1]
PRG0:D106  A2 08         li  x, 8"),
    (0xD108, "\
                    PRG0_loc_D108:
PRG0:D108  AD 16 40      ld  a, [JOYPAD_PORT1 => READ JOYPAD_PORT1]
PRG0:D10B  4A            shr a
PRG0:D10C  26 16         rol [RAM_loc_0016 => READ+WRITE RAM_loc_0016]
PRG0:D10E  CA            dec x
PRG0:D10F  D0 F7         bne PRG0_loc_D108 => TARGET PRG0_loc_D108"),
    (0xD111, "\
PRG0:D111  98            mov a, y
PRG0:D112  45 16         xor a, [RAM_loc_0016 => READ RAM_loc_0016]
PRG0:D114  85 18         st  a, [RAM_loc_0018 => WRITE RAM_loc_0018]
PRG0:D116  60            rts "),
    (0xD117, "\
                    PRG0_loc_D117:
PRG0:D117  A4 17         ld  y, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:D119  A9 01         li  a, 1
PRG0:D11B  8D 16 40      st  a, [JOYPAD_PORT1 => WRITE JOYPAD_PORT1]
PRG0:D11E  A9 00         li  a, 0
PRG0:D120  8D 16 40      st  a, [JOYPAD_PORT1 => WRITE JOYPAD_PORT1]
PRG0:D123  A2 08         li  x, 8"),
    (0xD125, "\
                    PRG0_loc_D125:
PRG0:D125  AD 17 40      ld  a, [JOYPAD_PORT2 => READ JOYPAD_PORT2]
PRG0:D128  4A            shr a
PRG0:D129  26 17         rol [RAM_loc_0017 => READ+WRITE RAM_loc_0017]
PRG0:D12B  CA            dec x
PRG0:D12C  D0 F7         bne PRG0_loc_D125 => TARGET PRG0_loc_D125"),
    (0xD12E, "\
PRG0:D12E  98            mov a, y
PRG0:D12F  45 17         xor a, [RAM_loc_0017 => READ RAM_loc_0017]
PRG0:D131  85 19         st  a, [RAM_loc_0019 => WRITE RAM_loc_0019]
PRG0:D133  60            rts "),
    (0xD134, "\
                    PRG0_loc_D134:
PRG0:D134  A5 12         ld  a, [RAM_loc_0012 => READ RAM_loc_0012]
PRG0:D136  29 EF         and a, 0xEF
PRG0:D138  8D 01 20      st  a, [PPU_CTRL_REG2 => WRITE PPU_CTRL_REG2]
PRG0:D13B  A9 FF         li  a, 0xFF
PRG0:D13D  85 1C         st  a, [RAM_loc_001C => WRITE RAM_loc_001C]"),
    (0xD13F, "\
                    PRG0_loc_D13F:
PRG0:D13F  A5 1C         ld  a, [RAM_loc_001C => READ RAM_loc_001C]
PRG0:D141  D0 FC         bne PRG0_loc_D13F => TARGET PRG0_loc_D13F"),
    (0xD143, "\
PRG0:D143  60            rts "),
    (0xD144, "\
                    PRG0_loc_D144:
PRG0:D144  85 1C         st  a, [RAM_loc_001C => WRITE RAM_loc_001C]"),
    (0xD146, "\
                    PRG0_loc_D146:
PRG0:D146  A5 1C         ld  a, [RAM_loc_001C => READ RAM_loc_001C]
PRG0:D148  D0 FC         bne PRG0_loc_D146 => TARGET PRG0_loc_D146"),
    (0xD14A, "\
PRG0:D14A  60            rts "),
    (0xD14B, "\
                    PRG0_loc_D14B:
PRG0:D14B  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:D14D  29 7F         and a, 0x7F
PRG0:D14F  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:D151  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:D154  60            rts "),
    (0xD155, "\
                    PRG0_loc_D155:
PRG0:D155  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:D157  09 80         or  a, 0x80
PRG0:D159  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:D15B  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:D15E  60            rts "),
    (0xD15F, "\
                    PRG0_loc_D15F:
PRG0:D15F  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:D162  10 FB         bpl PRG0_loc_D15F => TARGET PRG0_loc_D15F"),
    (0xD164, "\
PRG0:D164  60            rts "),
    (0xD165, "\
                    PRG0_loc_D165:
PRG0:D165  A8            mov y, a"),
    (0xD166, "\
                    PRG0_loc_D166:
PRG0:D166  A2 06         li  x, 6"),
    (0xD168, "\
                    PRG0_loc_D168:
PRG0:D168  A5 13         ld  a, [RAM_loc_0013 => READ RAM_loc_0013]"),
    (0xD16A, "\
                    PRG0_loc_D16A:
PRG0:D16A  C5 13         cmp a, [RAM_loc_0013 => READ RAM_loc_0013]
PRG0:D16C  F0 FC         beq PRG0_loc_D16A => TARGET PRG0_loc_D16A"),
    (0xD16E, "\
PRG0:D16E  CA            dec x
PRG0:D16F  D0 F7         bne PRG0_loc_D168 => TARGET PRG0_loc_D168"),
    (0xD171, "\
PRG0:D171  88            dec y
PRG0:D172  D0 F2         bne PRG0_loc_D166 => TARGET PRG0_loc_D166"),
    (0xD174, "\
PRG0:D174  60            rts "),
    (0xD175, "\
                    PRG0_loc_D175:
PRG0:D175  A9 20         li  a, 0x20"),
    (0xD177, "\
                    PRG0_loc_D177:
PRG0:D177  48            psh a
PRG0:D178  AE 02 20      ld  x, [PPU_STATUS => READ PPU_STATUS]
PRG0:D17B  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D17E  A9 00         li  a, 0
PRG0:D180  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D183  A9 FA         li  a, 0xFA
PRG0:D185  A0 04         li  y, 4"),
    (0xD187, "\
                    PRG0_loc_D187:
PRG0:D187  A2 20         li  x, 0x20"),
    (0xD189, "\
                    PRG0_loc_D189:
PRG0:D189  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D18C  CA            dec x
PRG0:D18D  D0 FA         bne PRG0_loc_D189 => TARGET PRG0_loc_D189"),
    (0xD18F, "\
PRG0:D18F  88            dec y
PRG0:D190  D0 F5         bne PRG0_loc_D187 => TARGET PRG0_loc_D187"),
    (0xD192, "\
PRG0:D192  68            pul a
PRG0:D193  09 03         or  a, 3
PRG0:D195  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D198  A9 C0         li  a, 0xC0
PRG0:D19A  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D19D  A9 00         li  a, 0
PRG0:D19F  A2 08         li  x, 8"),
    (0xD1A1, "\
                    PRG0_loc_D1A1:
PRG0:D1A1  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D1A4  CA            dec x
PRG0:D1A5  D0 FA         bne PRG0_loc_D1A1 => TARGET PRG0_loc_D1A1"),
    (0xD1A7, "\
PRG0:D1A7  60            rts "),
    (0xD1A8, "\
                    PRG0_loc_D1A8:
PRG0:D1A8  A9 24         li  a, 0x24
PRG0:D1AA  4C 77 D1      jmp PRG0_loc_D177 => TARGET PRG0_loc_D177"),
    (0xD1AD, "\
                    PRG0_loc_D1AD:
PRG0:D1AD  A9 20         li  a, 0x20"),
    (0xD1AF, "\
                    PRG0_loc_D1AF:
PRG0:D1AF  48            psh a
PRG0:D1B0  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:D1B3  A9 20         li  a, 0x20
PRG0:D1B5  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D1B8  A9 80         li  a, 0x80
PRG0:D1BA  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D1BD  A9 FA         li  a, 0xFA
PRG0:D1BF  A0 1A         li  y, 0x1A"),
    (0xD1C1, "\
                    PRG0_loc_D1C1:
PRG0:D1C1  A2 20         li  x, 0x20"),
    (0xD1C3, "\
                    PRG0_loc_D1C3:
PRG0:D1C3  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D1C6  CA            dec x
PRG0:D1C7  D0 FA         bne PRG0_loc_D1C3 => TARGET PRG0_loc_D1C3"),
    (0xD1C9, "\
PRG0:D1C9  88            dec y
PRG0:D1CA  D0 F5         bne PRG0_loc_D1C1 => TARGET PRG0_loc_D1C1"),
    (0xD1CC, "\
PRG0:D1CC  68            pul a
PRG0:D1CD  09 03         or  a, 3
PRG0:D1CF  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D1D2  A9 C8         li  a, 0xC8
PRG0:D1D4  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:D1D7  A9 00         li  a, 0
PRG0:D1D9  A2 38         li  x, 0x38"),
    (0xD1DB, "\
                    PRG0_loc_D1DB:
PRG0:D1DB  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:D1DE  CA            dec x
PRG0:D1DF  D0 FA         bne PRG0_loc_D1DB => TARGET PRG0_loc_D1DB"),
    (0xD1E1, "\
PRG0:D1E1  60            rts "),
    (0xD1E2, "\
                    PRG0_loc_D1E2:
PRG0:D1E2  A9 24         li  a, 0x24
PRG0:D1E4  4C AF D1      jmp PRG0_loc_D1AF => TARGET PRG0_loc_D1AF"),
    (0xD1E7, "\
                    PRG0_loc_D1E7:
PRG0:D1E7  A2 00         li  x, 0"),
    (0xD1E9, "\
                    PRG0_loc_D1E9:
PRG0:D1E9  A9 F8         li  a, 0xF8
PRG0:D1EB  9D 00 02      st  a, [RAM_loc_0200 + x]
PRG0:D1EE  E8            inc x
PRG0:D1EF  A9 00         li  a, 0
PRG0:D1F1  9D 00 02      st  a, [RAM_loc_0200 + x]
PRG0:D1F4  E8            inc x
PRG0:D1F5  9D 00 02      st  a, [RAM_loc_0200 + x]
PRG0:D1F8  E8            inc x
PRG0:D1F9  9D 00 02      st  a, [RAM_loc_0200 + x]
PRG0:D1FC  E8            inc x
PRG0:D1FD  D0 EA         bne PRG0_loc_D1E9 => TARGET PRG0_loc_D1E9"),
    (0xD1FF, "\
PRG0:D1FF  60            rts "),
    (0xD200, "\
                    PRG0_loc_D200:
PRG0:D200  A9 00         li  a, 0
PRG0:D202  A2 7E         li  x, 0x7E"),
    (0xD204, "\
                    PRG0_loc_D204:
PRG0:D204  CA            dec x
PRG0:D205  9D 00 05      st  a, [RAM_loc_0500 + x]
PRG0:D208  D0 FA         bne PRG0_loc_D204 => TARGET PRG0_loc_D204"),
    (0xD20A, "\
PRG0:D20A  85 5E         st  a, [RAM_loc_005E => WRITE RAM_loc_005E]
PRG0:D20C  85 5F         st  a, [RAM_loc_005F => WRITE RAM_loc_005F]
PRG0:D20E  60            rts "),
    (0xD20F, "\
                    PRG0_loc_D20F:
PRG0:D20F  86 BB         st  x, [RAM_loc_00BB => WRITE RAM_loc_00BB]
PRG0:D211  84 BC         st  y, [RAM_loc_00BC => WRITE RAM_loc_00BC]
PRG0:D213  85 BD         st  a, [RAM_loc_00BD => WRITE RAM_loc_00BD]
PRG0:D215  A8            mov y, a
PRG0:D216  A5 BB         ld  a, [RAM_loc_00BB => READ RAM_loc_00BB]
PRG0:D218  38            set c
PRG0:D219  E5 BD         sbc a, [RAM_loc_00BD => READ RAM_loc_00BD]
PRG0:D21B  85 BB         st  a, [RAM_loc_00BB => WRITE RAM_loc_00BB]
PRG0:D21D  A5 BC         ld  a, [RAM_loc_00BC => READ RAM_loc_00BC]
PRG0:D21F  E9 00         sbc a, 0
PRG0:D221  85 BC         st  a, [RAM_loc_00BC => WRITE RAM_loc_00BC]
PRG0:D223  B1 BB         ld  a, [[RAM_loc_00BB => READ RAM_loc_00BB] + y]
PRG0:D225  99 60 07      st  a, [RAM_loc_0760 + y]
PRG0:D228  C8            inc y
PRG0:D229  B1 BB         ld  a, [[RAM_loc_00BB => READ RAM_loc_00BB] + y]
PRG0:D22B  99 60 07      st  a, [RAM_loc_0760 + y]
PRG0:D22E  C8            inc y
PRG0:D22F  B1 BB         ld  a, [[RAM_loc_00BB => READ RAM_loc_00BB] + y]
PRG0:D231  99 60 07      st  a, [RAM_loc_0760 + y]
PRG0:D234  C8            inc y
PRG0:D235  B1 BB         ld  a, [[RAM_loc_00BB => READ RAM_loc_00BB] + y]
PRG0:D237  99 60 07      st  a, [RAM_loc_0760 + y]
PRG0:D23A  A5 BD         ld  a, [RAM_loc_00BD => READ RAM_loc_00BD]
PRG0:D23C  4A            shr a
PRG0:D23D  4A            shr a
PRG0:D23E  AA            mov x, a
PRG0:D23F  BD 0F 85      ld  a, [PRG0_loc_850F + x]
PRG0:D242  05 BE         or  a, [RAM_loc_00BE => READ RAM_loc_00BE]
PRG0:D244  85 BE         st  a, [RAM_loc_00BE => WRITE RAM_loc_00BE]
PRG0:D246  60            rts "),
    (0xD247, "\
PRG0:D247 [1417 unexplored byte(s)]
PRG0:D247 0F 00 7D 40 04 00 0E A9 04 00 0E A9 05 00 AD 40
PRG0:D257 07 00 80 00 0D 0B 0F D8 0F 00 40 00 03 00 04 08
PRG0:D267 0F 00 60 00 0F 00 60 00 00 00 20 11 02 01 00 24
PRG0:D277 E0 A1 2C 1F 0E 30 1F 0E 30 5F 1F 0E 2C 1F 0E 30
PRG0:D287 5F 5F 3F 2C 1F 0E 30 3F 30 3F 51 3F 1F 10 30 1F
PRG0:D297 0E 2E 3F 3F 3F 2B 1F 0C 2E 1F 0C 2E 5F 1F 0C 2B
PRG0:D2A7 1F 0C 2E 5F 5F 3F 2E 3F 33 3F 31 3F 30 3F 2E 3F
PRG0:D2B7 2C 3F 30 3F 2C 3F 30 3F 2C 3F 30 3F 2C 3F A5 2C
          ..."),
    (0xD7D0, "\
                    PRG0_loc_D7D0:
PRG0:D7D0  86 9A         st  x, [RAM_loc_009A => WRITE RAM_loc_009A]
PRG0:D7D2  84 9B         st  y, [RAM_loc_009B => WRITE RAM_loc_009B]
PRG0:D7D4  20 75 DB      jsr PRG0_loc_DB75 => TARGET PRG0_loc_DB75"),
    (0xD7D7, "\
PRG0:D7D7  F0 01         beq PRG0_loc_D7DA => TARGET PRG0_loc_D7DA"),
    (0xD7D9, "\
PRG0:D7D9  60            rts "),
    (0xD7DA, "\
                    PRG0_loc_D7DA:
PRG0:D7DA  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D7DD  10 03         bpl PRG0_loc_D7E2 => TARGET PRG0_loc_D7E2"),
    (0xD7DF, "\
PRG0:D7DF  A9 01         li  a, 1
PRG0:D7E1  60            rts "),
    (0xD7E2, "\
                    PRG0_loc_D7E2:
PRG0:D7E2  A9 01         li  a, 1
PRG0:D7E4  9D 39 07      st  a, [RAM_loc_0739 + x]
PRG0:D7E7  A9 00         li  a, 0
PRG0:D7E9  9D 3E 07      st  a, [RAM_loc_073E + x]
PRG0:D7EC  A5 9A         ld  a, [RAM_loc_009A => READ RAM_loc_009A]
PRG0:D7EE  9D 3A 07      st  a, [RAM_loc_073A + x]
PRG0:D7F1  9D 3C 07      st  a, [RAM_loc_073C + x]
PRG0:D7F4  A5 9B         ld  a, [RAM_loc_009B => READ RAM_loc_009B]
PRG0:D7F6  9D 3B 07      st  a, [RAM_loc_073B + x]
PRG0:D7F9  9D 3D 07      st  a, [RAM_loc_073D + x]
PRG0:D7FC  A9 C0         li  a, 0xC0
PRG0:D7FE  9D 38 07      st  a, [RAM_loc_0738 + x]
PRG0:D801  60            rts "),
    (0xD802, "\
                    PRG0_loc_D802:
PRG0:D802  C9 FF         cmp a, 0xFF
PRG0:D804  D0 13         bne PRG0_loc_D819 => TARGET PRG0_loc_D819"),
    (0xD806, "\
PRG0:D806  A9 00         li  a, 0"),
    (0xD808, "\
                    PRG0_loc_D808:
PRG0:D808  48            psh a
PRG0:D809  20 02 D8      jsr PRG0_loc_D802 => TARGET PRG0_loc_D802"),
    (0xD80C, "\
PRG0:D80C  D0 07         bne PRG0_loc_D815 => TARGET PRG0_loc_D815"),
    (0xD80E, "\
PRG0:D80E  68            pul a
PRG0:D80F  18            clr c
PRG0:D810  69 01         adc a, 1
PRG0:D812  4C 08 D8      jmp PRG0_loc_D808 => TARGET PRG0_loc_D808"),
    (0xD815, "\
                    PRG0_loc_D815:
PRG0:D815  68            pul a
PRG0:D816  A9 00         li  a, 0
PRG0:D818  60            rts "),
    (0xD819, "\
                    PRG0_loc_D819:
PRG0:D819  20 75 DB      jsr PRG0_loc_DB75 => TARGET PRG0_loc_DB75"),
    (0xD81C, "\
PRG0:D81C  F0 01         beq PRG0_loc_D81F => TARGET PRG0_loc_D81F"),
    (0xD81E, "\
PRG0:D81E  60            rts "),
    (0xD81F, "\
                    PRG0_loc_D81F:
PRG0:D81F  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D822  10 50         bpl PRG0_loc_D874 => TARGET PRG0_loc_D874"),
    (0xD824, "\
PRG0:D824  A8            mov y, a
PRG0:D825  29 60         and a, 0x60
PRG0:D827  F0 08         beq PRG0_loc_D831 => TARGET PRG0_loc_D831"),
    (0xD829, "\
PRG0:D829  A9 00         li  a, 0
PRG0:D82B  9D 38 07      st  a, [RAM_loc_0738 + x]
PRG0:D82E  4C 74 D8      jmp PRG0_loc_D874 => TARGET PRG0_loc_D874"),
    (0xD831, "\
                    PRG0_loc_D831:
PRG0:D831  20 FF D9      jsr PRG0_loc_D9FF => TARGET PRG0_loc_D9FF"),
    (0xD834, "\
PRG0:D834  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D837  48            psh a
PRG0:D838  A9 00         li  a, 0
PRG0:D83A  9D 38 07      st  a, [RAM_loc_0738 + x]
PRG0:D83D  68            pul a
PRG0:D83E  29 1F         and a, 0x1F
PRG0:D840  85 9A         st  a, [RAM_loc_009A => WRITE RAM_loc_009A]
PRG0:D842  A2 00         li  x, 0"),
    (0xD844, "\
                    PRG0_loc_D844:
PRG0:D844  8A            mov a, x
PRG0:D845  48            psh a
PRG0:D846  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D849  10 1C         bpl PRG0_loc_D867 => TARGET PRG0_loc_D867"),
    (0xD84B, "\
PRG0:D84B  29 20         and a, 0x20
PRG0:D84D  F0 18         beq PRG0_loc_D867 => TARGET PRG0_loc_D867"),
    (0xD84F, "\
PRG0:D84F  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D852  29 1F         and a, 0x1F
PRG0:D854  45 9A         xor a, [RAM_loc_009A => READ RAM_loc_009A]
PRG0:D856  D0 0F         bne PRG0_loc_D867 => TARGET PRG0_loc_D867"),
    (0xD858, "\
PRG0:D858  68            pul a
PRG0:D859  20 4D DB      jsr PRG0_loc_DB4D => TARGET PRG0_loc_DB4D"),
    (0xD85C, "\
PRG0:D85C  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D85F  29 DF         and a, 0xDF
PRG0:D861  9D 38 07      st  a, [RAM_loc_0738 + x]
PRG0:D864  4C 74 D8      jmp PRG0_loc_D874 => TARGET PRG0_loc_D874"),
    (0xD867, "\
                    PRG0_loc_D867:
PRG0:D867  68            pul a
PRG0:D868  18            clr c
PRG0:D869  69 07         adc a, 7
PRG0:D86B  AA            mov x, a
PRG0:D86C  C9 23         cmp a, 0x23
PRG0:D86E  90 D4         bcc PRG0_loc_D844 => TARGET PRG0_loc_D844"),
    (0xD870, "\
PRG0:D870  4C 74 D8      jmp PRG0_loc_D874 => TARGET PRG0_loc_D874"),
    (0xD873, "\
PRG0:D873 [1 unexplored byte(s)]
PRG0:D873 68"),
    (0xD874, "\
                    PRG0_loc_D874:
PRG0:D874  A9 00         li  a, 0
PRG0:D876  60            rts "),
    (0xD877, "\
PRG0:D877 [42 unexplored byte(s)]
PRG0:D877 C0 00 C0 00 C0 00 80 00 80 00 80 00 00 00 00 00
PRG0:D887 00 00 80 FF 80 FF 80 FF 00 D6 00 D6 00 D6 40 00
PRG0:D897 40 00 40 00 80 C9 80 C9 80 C9"),
    (0xD8A1, "\
                    PRG0_loc_D8A1:
PRG0:D8A1  A2 00         li  x, 0"),
    (0xD8A3, "\
                    PRG0_loc_D8A3:
PRG0:D8A3  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D8A6  10 05         bpl PRG0_loc_D8AD => TARGET PRG0_loc_D8AD"),
    (0xD8A8, "\
PRG0:D8A8  DE 39 07      dec [RAM_loc_0739 + x]
PRG0:D8AB  F0 0A         beq PRG0_loc_D8B7 => TARGET PRG0_loc_D8B7"),
    (0xD8AD, "\
                    PRG0_loc_D8AD:
PRG0:D8AD  8A            mov a, x
PRG0:D8AE  18            clr c
PRG0:D8AF  69 07         adc a, 7
PRG0:D8B1  AA            mov x, a
PRG0:D8B2  C9 23         cmp a, 0x23
PRG0:D8B4  90 ED         bcc PRG0_loc_D8A3 => TARGET PRG0_loc_D8A3"),
    (0xD8B6, "\
PRG0:D8B6  60            rts "),
    (0xD8B7, "\
                    PRG0_loc_D8B7:
PRG0:D8B7  BD 3C 07      ld  a, [RAM_loc_073C + x]
PRG0:D8BA  85 9A         st  a, [RAM_loc_009A => WRITE RAM_loc_009A]
PRG0:D8BC  BD 3D 07      ld  a, [RAM_loc_073D + x]
PRG0:D8BF  85 9B         st  a, [RAM_loc_009B => WRITE RAM_loc_009B]
PRG0:D8C1  A0 00         li  y, 0
PRG0:D8C3  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D8C5  29 E0         and a, 0xE0
PRG0:D8C7  C9 A0         cmp a, 0xA0
PRG0:D8C9  B0 32         bcs PRG0_loc_D8FD => TARGET PRG0_loc_D8FD"),
    (0xD8CB, "\
PRG0:D8CB  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D8CD  20 33 DA      jsr PRG0_loc_DA33 => TARGET PRG0_loc_DA33"),
    (0xD8D0, "\
PRG0:D8D0  BD 3E 07      ld  a, [RAM_loc_073E + x]
PRG0:D8D3  0A            shl a
PRG0:D8D4  A8            mov y, a
PRG0:D8D5  B9 74 DA      ld  a, [PRG0_loc_DA74 + y]
PRG0:D8D8  85 A3         st  a, [RAM_loc_00A3 => WRITE RAM_loc_00A3]
PRG0:D8DA  B9 75 DA      ld  a, [PRG0_loc_DA75 + y]
PRG0:D8DD  85 A4         st  a, [RAM_loc_00A4 => WRITE RAM_loc_00A4]
PRG0:D8DF  A0 00         li  y, 0
PRG0:D8E1  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D8E3  29 1F         and a, 0x1F
PRG0:D8E5  C9 1F         cmp a, 0x1F
PRG0:D8E7  F0 0E         beq PRG0_loc_D8F7 => TARGET PRG0_loc_D8F7"),
    (0xD8E9, "\
PRG0:D8E9  0A            shl a
PRG0:D8EA  A8            mov y, a
PRG0:D8EB  B1 A3         ld  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:D8ED  85 9C         st  a, [RAM_loc_009C => WRITE RAM_loc_009C]
PRG0:D8EF  C8            inc y
PRG0:D8F0  B1 A3         ld  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:D8F2  85 9D         st  a, [RAM_loc_009D => WRITE RAM_loc_009D]
PRG0:D8F4  20 24 DB      jsr PRG0_loc_DB24 => TARGET PRG0_loc_DB24"),
    (0xD8F7, "\
                    PRG0_loc_D8F7:
PRG0:D8F7  20 44 DB      jsr PRG0_loc_DB44 => TARGET PRG0_loc_DB44"),
    (0xD8FA, "\
PRG0:D8FA  4C AD D8      jmp PRG0_loc_D8AD => TARGET PRG0_loc_D8AD"),
    (0xD8FD, "\
                    PRG0_loc_D8FD:
PRG0:D8FD  C9 A0         cmp a, 0xA0
PRG0:D8FF  D0 1C         bne PRG0_loc_D91D => TARGET PRG0_loc_D91D"),
    (0xD901, "\
PRG0:D901  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D903  29 1F         and a, 0x1F
PRG0:D905  9D 3E 07      st  a, [RAM_loc_073E => WRITE RAM_loc_073E + x]
PRG0:D908  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D90B  29 60         and a, 0x60
PRG0:D90D  D0 03         bne PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD90F, "\
PRG0:D90F  20 4D DB      jsr PRG0_loc_DB4D => TARGET PRG0_loc_DB4D"),
    (0xD912, "\
                    PRG0_loc_D912:
PRG0:D912  20 44 DB      jsr PRG0_loc_DB44 => TARGET PRG0_loc_DB44"),
    (0xD915, "\
PRG0:D915  A9 01         li  a, 1
PRG0:D917  9D 39 07      st  a, [RAM_loc_0739 + x]
PRG0:D91A  4C AD D8      jmp PRG0_loc_D8AD => TARGET PRG0_loc_D8AD"),
    (0xD91D, "\
                    PRG0_loc_D91D:
PRG0:D91D  C9 C0         cmp a, 0xC0
PRG0:D91F  D0 21         bne PRG0_loc_D942 => TARGET PRG0_loc_D942"),
    (0xD921, "\
PRG0:D921  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D923  0A            shl a
PRG0:D924  0A            shl a
PRG0:D925  0A            shl a
PRG0:D926  20 33 DA      jsr PRG0_loc_DA33 => TARGET PRG0_loc_DA33"),
    (0xD929, "\
PRG0:D929  A0 00         li  y, 0
PRG0:D92B  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D92D  29 03         and a, 3
PRG0:D92F  85 9D         st  a, [RAM_loc_009D => WRITE RAM_loc_009D]
PRG0:D931  C8            inc y
PRG0:D932  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D934  85 9C         st  a, [RAM_loc_009C => WRITE RAM_loc_009C]
PRG0:D936  20 24 DB      jsr PRG0_loc_DB24 => TARGET PRG0_loc_DB24"),
    (0xD939, "\
PRG0:D939  20 44 DB      jsr PRG0_loc_DB44 => TARGET PRG0_loc_DB44"),
    (0xD93C, "\
PRG0:D93C  20 44 DB      jsr PRG0_loc_DB44 => TARGET PRG0_loc_DB44"),
    (0xD93F, "\
PRG0:D93F  4C AD D8      jmp PRG0_loc_D8AD => TARGET PRG0_loc_D8AD"),
    (0xD942, "\
                    PRG0_loc_D942:
PRG0:D942  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D944  29 1F         and a, 0x1F
PRG0:D946  C9 04         cmp a, 4
PRG0:D948  B0 37         bcs PRG0_loc_D981 => TARGET PRG0_loc_D981"),
    (0xD94A, "\
PRG0:D94A  29 03         and a, 3
PRG0:D94C  0A            shl a
PRG0:D94D  0A            shl a"),
    (0xD94E, "\
                    PRG0_loc_D94E:
PRG0:D94E  1D 38 07      or  a, [RAM_loc_0738 + x]
PRG0:D951  29 9F         and a, 0x9F
PRG0:D953  85 9E         st  a, [RAM_loc_009E => WRITE RAM_loc_009E]
PRG0:D955  9D 38 07      st  a, [RAM_loc_0738 => WRITE RAM_loc_0738 + x]
PRG0:D958  86 9F         st  x, [RAM_loc_009F => WRITE RAM_loc_009F]
PRG0:D95A  A2 00         li  x, 0"),
    (0xD95C, "\
                    PRG0_loc_D95C:
PRG0:D95C  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D95F  45 9E         xor a, [RAM_loc_009E => READ RAM_loc_009E]
PRG0:D961  D0 08         bne PRG0_loc_D96B => TARGET PRG0_loc_D96B"),
    (0xD963, "\
PRG0:D963  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D966  09 20         or  a, 0x20
PRG0:D968  9D 38 07      st  a, [RAM_loc_0738 + x]"),
    (0xD96B, "\
                    PRG0_loc_D96B:
PRG0:D96B  8A            mov a, x
PRG0:D96C  18            clr c
PRG0:D96D  69 07         adc a, 7
PRG0:D96F  AA            mov x, a
PRG0:D970  C9 23         cmp a, 0x23
PRG0:D972  90 E8         bcc PRG0_loc_D95C => TARGET PRG0_loc_D95C"),
    (0xD974, "\
PRG0:D974  A6 9F         ld  x, [RAM_loc_009F => READ RAM_loc_009F]
PRG0:D976  A5 9E         ld  a, [RAM_loc_009E => READ RAM_loc_009E]
PRG0:D978  9D 38 07      st  a, [RAM_loc_0738 + x]
PRG0:D97B  20 F4 D9      jsr PRG0_loc_D9F4 => TARGET PRG0_loc_D9F4"),
    (0xD97E, "\
PRG0:D97E  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD981, "\
                    PRG0_loc_D981:
PRG0:D981  C9 08         cmp a, 8
PRG0:D983  B0 0F         bcs PRG0_loc_D994 => TARGET PRG0_loc_D994"),
    (0xD985, "\
PRG0:D985  BD 3A 07      ld  a, [RAM_loc_073A + x]
PRG0:D988  9D 3C 07      st  a, [RAM_loc_073C => WRITE RAM_loc_073C + x]
PRG0:D98B  BD 3B 07      ld  a, [RAM_loc_073B + x]
PRG0:D98E  9D 3D 07      st  a, [RAM_loc_073D => WRITE RAM_loc_073D + x]
PRG0:D991  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD994, "\
                    PRG0_loc_D994:
PRG0:D994  C9 0C         cmp a, 12
PRG0:D996  B0 0A         bcs PRG0_loc_D9A2 => TARGET PRG0_loc_D9A2"),
    (0xD998, "\
PRG0:D998  8A            mov a, x
PRG0:D999  48            psh a
PRG0:D99A  20 1F D8      jsr PRG0_loc_D81F => TARGET PRG0_loc_D81F"),
    (0xD99D, "\
PRG0:D99D  68            pul a
PRG0:D99E  AA            mov x, a
PRG0:D99F  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD9A2, "\
                    PRG0_loc_D9A2:
PRG0:D9A2  C9 10         cmp a, 0x10
PRG0:D9A4  B0 2E         bcs PRG0_loc_D9D4 => TARGET PRG0_loc_D9D4"),
    (0xD9A6, "\
PRG0:D9A6  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D9A9  29 60         and a, 0x60
PRG0:D9AB  F0 03         beq PRG0_loc_D9B0 => TARGET PRG0_loc_D9B0"),
    (0xD9AD, "\
PRG0:D9AD  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD9B0, "\
                    PRG0_loc_D9B0:
PRG0:D9B0  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:D9B3  29 1F         and a, 0x1F
PRG0:D9B5  85 9C         st  a, [RAM_loc_009C => WRITE RAM_loc_009C]
PRG0:D9B7  A0 00         li  y, 0
PRG0:D9B9  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D9BB  29 03         and a, 3
PRG0:D9BD  18            clr c
PRG0:D9BE  65 9C         adc a, [RAM_loc_009C => READ RAM_loc_009C]
PRG0:D9C0  85 A3         st  a, [RAM_loc_00A3 => WRITE RAM_loc_00A3]
PRG0:D9C2  A9 40         li  a, 0x40
PRG0:D9C4  85 A4         st  a, [RAM_loc_00A4 => WRITE RAM_loc_00A4]
PRG0:D9C6  A0 01         li  y, 1
PRG0:D9C8  B1 9A         ld  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:D9CA  A0 00         li  y, 0
PRG0:D9CC  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:D9CE  20 44 DB      jsr PRG0_loc_DB44 => TARGET PRG0_loc_DB44"),
    (0xD9D1, "\
PRG0:D9D1  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD9D4, "\
                    PRG0_loc_D9D4:
PRG0:D9D4  C9 14         cmp a, 0x14
PRG0:D9D6  B0 06         bcs PRG0_loc_D9DE => TARGET PRG0_loc_D9DE"),
    (0xD9D8, "\
PRG0:D9D8  20 FF D9      jsr PRG0_loc_D9FF => TARGET PRG0_loc_D9FF"),
    (0xD9DB, "\
PRG0:D9DB  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD9DE, "\
                    PRG0_loc_D9DE:
PRG0:D9DE  C9 18         cmp a, 0x18
PRG0:D9E0  B0 06         bcs PRG0_loc_D9E8 => TARGET PRG0_loc_D9E8"),
    (0xD9E2, "\
PRG0:D9E2  20 F4 D9      jsr PRG0_loc_D9F4 => TARGET PRG0_loc_D9F4"),
    (0xD9E5, "\
PRG0:D9E5  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD9E8, "\
                    PRG0_loc_D9E8:
PRG0:D9E8  C9 38         cmp a, 0x38
PRG0:D9EA  B0 05         bcs PRG0_loc_D9F1 => TARGET PRG0_loc_D9F1"),
    (0xD9EC, "\
PRG0:D9EC  A9 10         li  a, 0x10
PRG0:D9EE  4C 4E D9      jmp PRG0_loc_D94E => TARGET PRG0_loc_D94E"),
    (0xD9F1, "\
                    PRG0_loc_D9F1:
PRG0:D9F1  4C 12 D9      jmp PRG0_loc_D912 => TARGET PRG0_loc_D912"),
    (0xD9F4, "\
                    PRG0_loc_D9F4:
PRG0:D9F4  20 0C DA      jsr PRG0_loc_DA0C => TARGET PRG0_loc_DA0C"),
    (0xD9F7, "\
PRG0:D9F7  05 99         or  a, [RAM_loc_0099 => READ RAM_loc_0099]
PRG0:D9F9  85 99         st  a, [RAM_loc_0099 => WRITE RAM_loc_0099]
PRG0:D9FB  8D 15 40      st  a, [SND_MASTER_CTRL => WRITE SND_MASTER_CTRL]
PRG0:D9FE  60            rts "),
    (0xD9FF, "\
                    PRG0_loc_D9FF:
PRG0:D9FF  20 0C DA      jsr PRG0_loc_DA0C => TARGET PRG0_loc_DA0C"),
    (0xDA02, "\
PRG0:DA02  49 FF         xor a, 0xFF
PRG0:DA04  25 99         and a, [RAM_loc_0099 => READ RAM_loc_0099]
PRG0:DA06  85 99         st  a, [RAM_loc_0099 => WRITE RAM_loc_0099]
PRG0:DA08  8D 15 40      st  a, [SND_MASTER_CTRL => WRITE SND_MASTER_CTRL]
PRG0:DA0B  60            rts "),
    (0xDA0C, "\
                    PRG0_loc_DA0C:
PRG0:DA0C  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:DA0F  29 1F         and a, 0x1F
PRG0:DA11  4A            shr a
PRG0:DA12  4A            shr a
PRG0:DA13  A8            mov y, a
PRG0:DA14  A9 01         li  a, 1
PRG0:DA16  C8            inc y"),
    (0xDA17, "\
                    PRG0_loc_DA17:
PRG0:DA17  88            dec y
PRG0:DA18  F0 04         beq PRG0_loc_DA1E => TARGET PRG0_loc_DA1E"),
    (0xDA1A, "\
PRG0:DA1A  0A            shl a
PRG0:DA1B  4C 17 DA      jmp PRG0_loc_DA17 => TARGET PRG0_loc_DA17"),
    (0xDA1E, "\
                    PRG0_loc_DA1E:
PRG0:DA1E  60            rts "),
    (0xDA1F, "\
PRG0:DA1F [20 unexplored byte(s)]
PRG0:DA1F 08 01 10 05 20 08 40 0F 80 1F 04 01 08 03 10 04
PRG0:DA2F 20 07 40 10"),
    (0xDA33, "\
                    PRG0_loc_DA33:
PRG0:DA33  4A            shr a
PRG0:DA34  4A            shr a
PRG0:DA35  4A            shr a
PRG0:DA36  4A            shr a
PRG0:DA37  29 FE         and a, 0xFE
PRG0:DA39  A8            mov y, a
PRG0:DA3A  A5 A5         ld  a, [RAM_loc_00A5 => READ RAM_loc_00A5]
PRG0:DA3C  F0 09         beq PRG0_loc_DA47 => TARGET PRG0_loc_DA47"),
    (0xDA3E, "\
PRG0:DA3E  E0 0E         cmp x, 14
PRG0:DA40  B0 05         bcs PRG0_loc_DA47 => TARGET PRG0_loc_DA47"),
    (0xDA42, "\
PRG0:DA42  98            mov a, y
PRG0:DA43  18            clr c
PRG0:DA44  69 0A         adc a, 10
PRG0:DA46  A8            mov y, a"),
    (0xDA47, "\
                    PRG0_loc_DA47:
PRG0:DA47  B9 1F DA      ld  a, [PRG0_loc_DA1F + y]
PRG0:DA4A  9D 39 07      st  a, [RAM_loc_0739 + x]
PRG0:DA4D  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:DA50  29 60         and a, 0x60
PRG0:DA52  D0 1F         bne PRG0_loc_DA73 => TARGET PRG0_loc_DA73"),
    (0xDA54, "\
PRG0:DA54  C8            inc y
PRG0:DA55  B9 1F DA      ld  a, [PRG0_loc_DA1F + y]
PRG0:DA58  85 9E         st  a, [RAM_loc_009E => WRITE RAM_loc_009E]
PRG0:DA5A  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:DA5D  29 1F         and a, 0x1F
PRG0:DA5F  85 A3         st  a, [RAM_loc_00A3 => WRITE RAM_loc_00A3]
PRG0:DA61  A9 40         li  a, 0x40
PRG0:DA63  85 A4         st  a, [RAM_loc_00A4 => WRITE RAM_loc_00A4]
PRG0:DA65  BD 3E 07      ld  a, [RAM_loc_073E + x]
PRG0:DA68  0A            shl a
PRG0:DA69  A8            mov y, a
PRG0:DA6A  B9 77 D8      ld  a, [PRG0_loc_D877 + y]
PRG0:DA6D  05 9E         or  a, [RAM_loc_009E => READ RAM_loc_009E]
PRG0:DA6F  A0 00         li  y, 0
PRG0:DA71  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]"),
    (0xDA73, "\
                    PRG0_loc_DA73:
PRG0:DA73  60            rts "),
    (0xDA74, "\
PRG0:DA74 [176 unexplored byte(s)]
PRG0:DA74 B4 DA CC DA E4 DA B4 DA CC DA E4 DA B4 DA CC DA
PRG0:DA84 E4 DA B4 DA CC DA E4 DA B4 DA CC DA E4 DA B4 DA
PRG0:DA94 CC DA E4 DA B4 DA CC DA E4 DA B4 DA CC DA E4 DA
PRG0:DAA4 B4 DA CC DA E4 DA B4 DA CC DA E4 DA B4 DA CC DA
PRG0:DAB4 52 03 25 03 FD 02 CC 02 A7 02 7C 02 5A 02 3B 02
PRG0:DAC4 13 02 FD 01 DE 01 C6 01 AB 01 91 01 7A 01 67 01
PRG0:DAD4 51 01 3F 01 2C 01 1C 01 0D 01 FE 00 EF 00 E2 00
PRG0:DAE4 D5 00 C8 00 BE 00 B3 00 A9 00 9F 00 96 00 8E 00
          ..."),
    (0xDB24, "\
                    PRG0_loc_DB24:
PRG0:DB24  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:DB27  29 60         and a, 0x60
PRG0:DB29  D0 18         bne PRG0_loc_DB43 => TARGET PRG0_loc_DB43"),
    (0xDB2B, "\
PRG0:DB2B  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:DB2E  29 1F         and a, 0x1F
PRG0:DB30  85 A3         st  a, [RAM_loc_00A3 => WRITE RAM_loc_00A3]
PRG0:DB32  A9 40         li  a, 0x40
PRG0:DB34  85 A4         st  a, [RAM_loc_00A4 => WRITE RAM_loc_00A4]
PRG0:DB36  A0 02         li  y, 2
PRG0:DB38  A5 9C         ld  a, [RAM_loc_009C => READ RAM_loc_009C]
PRG0:DB3A  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:DB3C  C8            inc y
PRG0:DB3D  A5 9D         ld  a, [RAM_loc_009D => READ RAM_loc_009D]
PRG0:DB3F  09 08         or  a, 8
PRG0:DB41  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]"),
    (0xDB43, "\
                    PRG0_loc_DB43:
PRG0:DB43  60            rts "),
    (0xDB44, "\
                    PRG0_loc_DB44:
PRG0:DB44  FE 3C 07      inc [RAM_loc_073C + x]
PRG0:DB47  D0 03         bne PRG0_loc_DB4C => TARGET PRG0_loc_DB4C"),
    (0xDB49, "\
PRG0:DB49  FE 3D 07      inc [RAM_loc_073D + x]"),
    (0xDB4C, "\
                    PRG0_loc_DB4C:
PRG0:DB4C  60            rts "),
    (0xDB4D, "\
                    PRG0_loc_DB4D:
PRG0:DB4D  BD 3E 07      ld  a, [RAM_loc_073E + x]
PRG0:DB50  0A            shl a
PRG0:DB51  85 9D         st  a, [RAM_loc_009D => WRITE RAM_loc_009D]
PRG0:DB53  BD 38 07      ld  a, [RAM_loc_0738 + x]
PRG0:DB56  29 1F         and a, 0x1F
PRG0:DB58  85 9A         st  a, [RAM_loc_009A => WRITE RAM_loc_009A]
PRG0:DB5A  A9 40         li  a, 0x40
PRG0:DB5C  85 9B         st  a, [RAM_loc_009B => WRITE RAM_loc_009B]
PRG0:DB5E  A4 9D         ld  y, [RAM_loc_009D => READ RAM_loc_009D]
PRG0:DB60  B9 77 D8      ld  a, [PRG0_loc_D877 + y]
PRG0:DB63  A0 00         li  y, 0
PRG0:DB65  91 9A         st  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:DB67  A4 9D         ld  y, [RAM_loc_009D => READ RAM_loc_009D]
PRG0:DB69  C8            inc y
PRG0:DB6A  B9 77 D8      ld  a, [PRG0_loc_D877 + y]
PRG0:DB6D  A0 01         li  y, 1
PRG0:DB6F  91 9A         st  a, [[RAM_loc_009A => READ RAM_loc_009A] + y]
PRG0:DB71  20 F4 D9      jsr PRG0_loc_D9F4 => TARGET PRG0_loc_D9F4"),
    (0xDB74, "\
PRG0:DB74  60            rts "),
    (0xDB75, "\
                    PRG0_loc_DB75:
PRG0:DB75  C9 05         cmp a, 5
PRG0:DB77  B0 09         bcs PRG0_loc_DB82 => TARGET PRG0_loc_DB82"),
    (0xDB79, "\
PRG0:DB79  AA            mov x, a
PRG0:DB7A  A0 07         li  y, 7
PRG0:DB7C  20 85 DB      jsr PRG0_loc_DB85 => TARGET PRG0_loc_DB85"),
    (0xDB7F, "\
PRG0:DB7F  A9 00         li  a, 0
PRG0:DB81  60            rts "),
    (0xDB82, "\
                    PRG0_loc_DB82:
PRG0:DB82  A9 FF         li  a, 0xFF
PRG0:DB84  60            rts "),
    (0xDB85, "\
                    PRG0_loc_DB85:
PRG0:DB85  84 A0         st  y, [RAM_loc_00A0 => WRITE RAM_loc_00A0]
PRG0:DB87  86 A2         st  x, [RAM_loc_00A2 => WRITE RAM_loc_00A2]
PRG0:DB89  A9 00         li  a, 0
PRG0:DB8B  85 A1         st  a, [RAM_loc_00A1 => WRITE RAM_loc_00A1]
PRG0:DB8D  A2 08         li  x, 8"),
    (0xDB8F, "\
                    PRG0_loc_DB8F:
PRG0:DB8F  0A            shl a
PRG0:DB90  26 A1         rol [RAM_loc_00A1 => READ+WRITE RAM_loc_00A1]
PRG0:DB92  06 A0         shl [RAM_loc_00A0 => READ+WRITE RAM_loc_00A0]
PRG0:DB94  90 07         bcc PRG0_loc_DB9D => TARGET PRG0_loc_DB9D"),
    (0xDB96, "\
PRG0:DB96  18            clr c
PRG0:DB97  65 A2         adc a, [RAM_loc_00A2 => READ RAM_loc_00A2]
PRG0:DB99  90 02         bcc PRG0_loc_DB9D => TARGET PRG0_loc_DB9D"),
    (0xDB9B, "\
PRG0:DB9B  E6 A1         inc [RAM_loc_00A1 => READ+WRITE RAM_loc_00A1]"),
    (0xDB9D, "\
                    PRG0_loc_DB9D:
PRG0:DB9D  CA            dec x
PRG0:DB9E  D0 EF         bne PRG0_loc_DB8F => TARGET PRG0_loc_DB8F"),
    (0xDBA0, "\
PRG0:DBA0  AA            mov x, a
PRG0:DBA1  A4 A1         ld  y, [RAM_loc_00A1 => READ RAM_loc_00A1]
PRG0:DBA3  60            rts "),
    (0xDBA4, "\
                    PRG0_loc_DBA4:
PRG0:DBA4  A9 40         li  a, 0x40
PRG0:DBA6  85 A4         st  a, [RAM_loc_00A4 => WRITE RAM_loc_00A4]
PRG0:DBA8  A9 00         li  a, 0
PRG0:DBAA  85 A3         st  a, [RAM_loc_00A3 => WRITE RAM_loc_00A3]
PRG0:DBAC  A8            mov y, a
PRG0:DBAD  A5 BE         ld  a, [RAM_loc_00BE => READ RAM_loc_00BE]"),
    (0xDBAF, "\
                    PRG0_loc_DBAF:
PRG0:DBAF  4A            shr a
PRG0:DBB0  48            psh a
PRG0:DBB1  90 2E         bcc PRG0_loc_DBE1 => TARGET PRG0_loc_DBE1"),
    (0xDBB3, "\
PRG0:DBB3  98            mov a, y
PRG0:DBB4  4A            shr a
PRG0:DBB5  4A            shr a
PRG0:DBB6  AA            mov x, a
PRG0:DBB7  BD 0F 85      ld  a, [PRG0_loc_850F + x]
PRG0:DBBA  05 99         or  a, [RAM_loc_0099 => READ RAM_loc_0099]
PRG0:DBBC  85 99         st  a, [RAM_loc_0099 => WRITE RAM_loc_0099]
PRG0:DBBE  8D 15 40      st  a, [SND_MASTER_CTRL => WRITE SND_MASTER_CTRL]
PRG0:DBC1  B9 60 07      ld  a, [RAM_loc_0760 + y]
PRG0:DBC4  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:DBC6  C8            inc y
PRG0:DBC7  B9 60 07      ld  a, [RAM_loc_0760 + y]
PRG0:DBCA  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:DBCC  C8            inc y
PRG0:DBCD  B9 60 07      ld  a, [RAM_loc_0760 + y]
PRG0:DBD0  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]
PRG0:DBD2  C8            inc y
PRG0:DBD3  B9 60 07      ld  a, [RAM_loc_0760 + y]
PRG0:DBD6  91 A3         st  a, [[RAM_loc_00A3 => READ RAM_loc_00A3] + y]"),
    (0xDBD8, "\
                    PRG0_loc_DBD8:
PRG0:DBD8  C8            inc y
PRG0:DBD9  C0 10         cmp y, 0x10
PRG0:DBDB  B0 0A         bcs PRG0_loc_DBE7 => TARGET PRG0_loc_DBE7"),
    (0xDBDD, "\
PRG0:DBDD  68            pul a
PRG0:DBDE  4C AF DB      jmp PRG0_loc_DBAF => TARGET PRG0_loc_DBAF"),
    (0xDBE1, "\
                    PRG0_loc_DBE1:
PRG0:DBE1  C8            inc y
PRG0:DBE2  C8            inc y
PRG0:DBE3  C8            inc y
PRG0:DBE4  4C D8 DB      jmp PRG0_loc_DBD8 => TARGET PRG0_loc_DBD8"),
    (0xDBE7, "\
                    PRG0_loc_DBE7:
PRG0:DBE7  68            pul a
PRG0:DBE8  A9 00         li  a, 0
PRG0:DBEA  85 BE         st  a, [RAM_loc_00BE => WRITE RAM_loc_00BE]
PRG0:DBEC  60            rts "),
    (0xDBED, "\
                    VEC_NMI:
PRG0:DBED  48            psh a
PRG0:DBEE  8A            mov a, x
PRG0:DBEF  48            psh a
PRG0:DBF0  98            mov a, y
PRG0:DBF1  48            psh a
PRG0:DBF2  E6 13         inc [RAM_loc_0013 => READ+WRITE RAM_loc_0013]
PRG0:DBF4  CE 5B 07      dec [RAM_loc_075B => READ+WRITE RAM_loc_075B]
PRG0:DBF7  D0 0D         bne PRG0_loc_DC06 => TARGET PRG0_loc_DC06"),
    (0xDBF9, "\
PRG0:DBF9  AD 5C 07      ld  a, [RAM_loc_075C => READ RAM_loc_075C]
PRG0:DBFC  29 7F         and a, 0x7F
PRG0:DBFE  8D 5C 07      st  a, [RAM_loc_075C => WRITE RAM_loc_075C]
PRG0:DC01  49 FF         xor a, 0xFF
PRG0:DC03  8D 5D 07      st  a, [RAM_loc_075D => WRITE RAM_loc_075D]"),
    (0xDC06, "\
                    PRG0_loc_DC06:
PRG0:DC06  A5 1C         ld  a, [RAM_loc_001C => READ RAM_loc_001C]
PRG0:DC08  F0 25         beq PRG0_loc_DC2F => TARGET PRG0_loc_DC2F"),
    (0xDC0A, "\
PRG0:DC0A  C9 FF         cmp a, 0xFF
PRG0:DC0C  F0 09         beq PRG0_loc_DC17 => TARGET PRG0_loc_DC17"),
    (0xDC0E, "\
PRG0:DC0E  85 14         st  a, [RAM_loc_0014 => WRITE RAM_loc_0014]
PRG0:DC10  A2 00         li  x, 0
PRG0:DC12  86 1C         st  x, [RAM_loc_001C => WRITE RAM_loc_001C]
PRG0:DC14  4C 33 DC      jmp PRG0_loc_DC33 => TARGET PRG0_loc_DC33"),
    (0xDC17, "\
                    PRG0_loc_DC17:
PRG0:DC17  A5 12         ld  a, [RAM_loc_0012 => READ RAM_loc_0012]
PRG0:DC19  29 E7         and a, 0xE7
PRG0:DC1B  85 12         st  a, [RAM_loc_0012 => WRITE RAM_loc_0012]
PRG0:DC1D  8D 01 20      st  a, [PPU_CTRL_REG2 => WRITE PPU_CTRL_REG2]
PRG0:DC20  A9 00         li  a, 0
PRG0:DC22  85 1C         st  a, [RAM_loc_001C => WRITE RAM_loc_001C]
PRG0:DC24  85 14         st  a, [RAM_loc_0014 => WRITE RAM_loc_0014]"),
    (0xDC26, "\
                    PRG0_loc_DC26:
PRG0:DC26  20 A1 D8      jsr PRG0_loc_D8A1 => TARGET PRG0_loc_D8A1"),
    (0xDC29, "\
PRG0:DC29  20 A4 DB      jsr PRG0_loc_DBA4 => TARGET PRG0_loc_DBA4"),
    (0xDC2C, "\
PRG0:DC2C  4C 94 DF      jmp PRG0_loc_DF94 => TARGET PRG0_loc_DF94"),
    (0xDC2F, "\
                    PRG0_loc_DC2F:
PRG0:DC2F  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DC31  F0 F3         beq PRG0_loc_DC26 => TARGET PRG0_loc_DC26"),
    (0xDC33, "\
                    PRG0_loc_DC33:
PRG0:DC33  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:DC35  29 7F         and a, 0x7F
PRG0:DC37  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:DC39  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:DC3C  A5 12         ld  a, [RAM_loc_0012 => READ RAM_loc_0012]
PRG0:DC3E  29 E7         and a, 0xE7
PRG0:DC40  85 12         st  a, [RAM_loc_0012 => WRITE RAM_loc_0012]
PRG0:DC42  8D 01 20      st  a, [PPU_CTRL_REG2 => WRITE PPU_CTRL_REG2]
PRG0:DC45  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DC47  29 02         and a, 2
PRG0:DC49  D0 0F         bne PRG0_loc_DC5A => TARGET PRG0_loc_DC5A"),
    (0xDC4B, "\
PRG0:DC4B  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DC4D  29 10         and a, 0x10
PRG0:DC4F  D0 0C         bne PRG0_loc_DC5D => TARGET PRG0_loc_DC5D"),
    (0xDC51, "\
PRG0:DC51  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DC53  29 20         and a, 0x20
PRG0:DC55  D0 52         bne PRG0_loc_DCA9 => TARGET PRG0_loc_DCA9"),
    (0xDC57, "\
PRG0:DC57  4C 25 DE      jmp PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDC5A, "\
                    PRG0_loc_DC5A:
PRG0:DC5A  4C D5 DC      jmp PRG0_loc_DCD5 => TARGET PRG0_loc_DCD5"),
    (0xDC5D, "\
                    PRG0_loc_DC5D:
PRG0:DC5D  AD 7A 07      ld  a, [RAM_loc_077A => READ RAM_loc_077A]
PRG0:DC60  D0 08         bne PRG0_loc_DC6A => TARGET PRG0_loc_DC6A"),
    (0xDC62, "\
PRG0:DC62  A2 2D         li  x, 0x2D
PRG0:DC64  A0 FA         li  y, 0xFA
PRG0:DC66  98            mov a, y
PRG0:DC67  4C 7D DC      jmp PRG0_loc_DC7D => TARGET PRG0_loc_DC7D"),
    (0xDC6A, "\
                    PRG0_loc_DC6A:
PRG0:DC6A  C9 01         cmp a, 1
PRG0:DC6C  D0 09         bne PRG0_loc_DC77 => TARGET PRG0_loc_DC77"),
    (0xDC6E, "\
PRG0:DC6E  A2 FA         li  x, 0xFA
PRG0:DC70  A0 2D         li  y, 0x2D
PRG0:DC72  A9 FA         li  a, 0xFA
PRG0:DC74  4C 7D DC      jmp PRG0_loc_DC7D => TARGET PRG0_loc_DC7D"),
    (0xDC77, "\
                    PRG0_loc_DC77:
PRG0:DC77  A2 FA         li  x, 0xFA
PRG0:DC79  A0 FA         li  y, 0xFA
PRG0:DC7B  A9 2D         li  a, 0x2D"),
    (0xDC7D, "\
                    PRG0_loc_DC7D:
PRG0:DC7D  48            psh a
PRG0:DC7E  A9 22         li  a, 0x22
PRG0:DC80  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DC83  A9 AB         li  a, 0xAB
PRG0:DC85  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DC88  68            pul a
PRG0:DC89  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DC8C  A9 22         li  a, 0x22
PRG0:DC8E  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DC91  A9 8B         li  a, 0x8B
PRG0:DC93  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DC96  8C 07 20      st  y, [PPU_DATA => WRITE PPU_DATA]
PRG0:DC99  A9 22         li  a, 0x22
PRG0:DC9B  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DC9E  A9 6B         li  a, 0x6B
PRG0:DCA0  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCA3  8E 07 20      st  x, [PPU_DATA => WRITE PPU_DATA]
PRG0:DCA6  4C 25 DE      jmp PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDCA9, "\
                    PRG0_loc_DCA9:
PRG0:DCA9  A5 C8         ld  a, [RAM_loc_00C8 => READ RAM_loc_00C8]
PRG0:DCAB  F0 07         beq PRG0_loc_DCB4 => TARGET PRG0_loc_DCB4"),
    (0xDCAD, "\
PRG0:DCAD  A2 2D         li  x, 0x2D
PRG0:DCAF  A0 FA         li  y, 0xFA
PRG0:DCB1  4C B8 DC      jmp PRG0_loc_DCB8 => TARGET PRG0_loc_DCB8"),
    (0xDCB4, "\
                    PRG0_loc_DCB4:
PRG0:DCB4  A2 FA         li  x, 0xFA
PRG0:DCB6  A0 2D         li  y, 0x2D"),
    (0xDCB8, "\
                    PRG0_loc_DCB8:
PRG0:DCB8  A9 21         li  a, 0x21
PRG0:DCBA  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCBD  A9 8B         li  a, 0x8B
PRG0:DCBF  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCC2  8E 07 20      st  x, [PPU_DATA => WRITE PPU_DATA]
PRG0:DCC5  A9 21         li  a, 0x21
PRG0:DCC7  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCCA  A9 CB         li  a, 0xCB
PRG0:DCCC  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCCF  8C 07 20      st  y, [PPU_DATA => WRITE PPU_DATA]
PRG0:DCD2  4C 25 DE      jmp PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDCD5, "\
                    PRG0_loc_DCD5:
PRG0:DCD5  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DCD8  A5 49         ld  a, [RAM_loc_0049 => READ RAM_loc_0049]
PRG0:DCDA  F0 19         beq PRG0_loc_DCF5 => TARGET PRG0_loc_DCF5"),
    (0xDCDC, "\
PRG0:DCDC  A0 F0         li  y, 0xF0
PRG0:DCDE  C9 16         cmp a, 0x16
PRG0:DCE0  B0 06         bcs PRG0_loc_DCE8 => TARGET PRG0_loc_DCE8"),
    (0xDCE2, "\
PRG0:DCE2  29 01         and a, 1
PRG0:DCE4  F0 02         beq PRG0_loc_DCE8 => TARGET PRG0_loc_DCE8"),
    (0xDCE6, "\
PRG0:DCE6  A0 FA         li  y, 0xFA"),
    (0xDCE8, "\
                    PRG0_loc_DCE8:
PRG0:DCE8  A9 20         li  a, 0x20
PRG0:DCEA  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCED  A9 4A         li  a, 0x4A
PRG0:DCEF  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DCF2  8C 07 20      st  y, [PPU_DATA => WRITE PPU_DATA]"),
    (0xDCF5, "\
                    PRG0_loc_DCF5:
PRG0:DCF5  A5 4B         ld  a, [RAM_loc_004B => READ RAM_loc_004B]
PRG0:DCF7  F0 19         beq PRG0_loc_DD12 => TARGET PRG0_loc_DD12"),
    (0xDCF9, "\
PRG0:DCF9  A0 ED         li  y, 0xED
PRG0:DCFB  C9 16         cmp a, 0x16
PRG0:DCFD  B0 06         bcs PRG0_loc_DD05 => TARGET PRG0_loc_DD05"),
    (0xDCFF, "\
PRG0:DCFF  29 01         and a, 1
PRG0:DD01  F0 02         beq PRG0_loc_DD05 => TARGET PRG0_loc_DD05"),
    (0xDD03, "\
PRG0:DD03  A0 FA         li  y, 0xFA"),
    (0xDD05, "\
                    PRG0_loc_DD05:
PRG0:DD05  A9 20         li  a, 0x20
PRG0:DD07  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DD0A  A9 4B         li  a, 0x4B
PRG0:DD0C  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DD0F  8C 07 20      st  y, [PPU_DATA => WRITE PPU_DATA]"),
    (0xDD12, "\
                    PRG0_loc_DD12:
PRG0:DD12  A5 B8         ld  a, [RAM_loc_00B8 => READ RAM_loc_00B8]
PRG0:DD14  F0 19         beq PRG0_loc_DD2F => TARGET PRG0_loc_DD2F"),
    (0xDD16, "\
PRG0:DD16  A0 EF         li  y, 0xEF
PRG0:DD18  C9 16         cmp a, 0x16
PRG0:DD1A  B0 06         bcs PRG0_loc_DD22 => TARGET PRG0_loc_DD22"),
    (0xDD1C, "\
PRG0:DD1C  29 01         and a, 1
PRG0:DD1E  F0 02         beq PRG0_loc_DD22 => TARGET PRG0_loc_DD22"),
    (0xDD20, "\
PRG0:DD20  A0 FA         li  y, 0xFA"),
    (0xDD22, "\
                    PRG0_loc_DD22:
PRG0:DD22  A9 20         li  a, 0x20
PRG0:DD24  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DD27  A9 6A         li  a, 0x6A
PRG0:DD29  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DD2C  8C 07 20      st  y, [PPU_DATA => WRITE PPU_DATA]"),
    (0xDD2F, "\
                    PRG0_loc_DD2F:
PRG0:DD2F  A5 48         ld  a, [RAM_loc_0048 => READ RAM_loc_0048]
PRG0:DD31  F0 19         beq PRG0_loc_DD4C => TARGET PRG0_loc_DD4C"),
    (0xDD33, "\
PRG0:DD33  A0 EE         li  y, 0xEE
PRG0:DD35  C9 16         cmp a, 0x16
PRG0:DD37  B0 06         bcs PRG0_loc_DD3F => TARGET PRG0_loc_DD3F"),
    (0xDD39, "\
PRG0:DD39  29 01         and a, 1
PRG0:DD3B  F0 02         beq PRG0_loc_DD3F => TARGET PRG0_loc_DD3F"),
    (0xDD3D, "\
PRG0:DD3D  A0 FA         li  y, 0xFA"),
    (0xDD3F, "\
                    PRG0_loc_DD3F:
PRG0:DD3F  A9 20         li  a, 0x20
PRG0:DD41  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DD44  A9 6B         li  a, 0x6B
PRG0:DD46  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DD49  8C 07 20      st  y, [PPU_DATA => WRITE PPU_DATA]"),
    (0xDD4C, "\
                    PRG0_loc_DD4C:
PRG0:DD4C  A5 60         ld  a, [RAM_loc_0060 => READ RAM_loc_0060]
PRG0:DD4E  F0 0C         beq PRG0_loc_DD5C => TARGET PRG0_loc_DD5C"),
    (0xDD50, "\
PRG0:DD50  AA            mov x, a
PRG0:DD51  A0 07         li  y, 7
PRG0:DD53  A9 62         li  a, 0x62
PRG0:DD55  20 40 D0      jsr PRG0_loc_D040 => TARGET PRG0_loc_D040"),
    (0xDD58, "\
PRG0:DD58  A9 00         li  a, 0
PRG0:DD5A  85 60         st  a, [RAM_loc_0060 => WRITE RAM_loc_0060]"),
    (0xDD5C, "\
                    PRG0_loc_DD5C:
PRG0:DD5C  A5 69         ld  a, [RAM_loc_0069 => READ RAM_loc_0069]
PRG0:DD5E  F0 0C         beq PRG0_loc_DD6C => TARGET PRG0_loc_DD6C"),
    (0xDD60, "\
PRG0:DD60  AA            mov x, a
PRG0:DD61  A0 03         li  y, 3
PRG0:DD63  A9 5C         li  a, 0x5C
PRG0:DD65  20 40 D0      jsr PRG0_loc_D040 => TARGET PRG0_loc_D040"),
    (0xDD68, "\
PRG0:DD68  A9 00         li  a, 0
PRG0:DD6A  85 69         st  a, [RAM_loc_0069 => WRITE RAM_loc_0069]"),
    (0xDD6C, "\
                    PRG0_loc_DD6C:
PRG0:DD6C  A5 6D         ld  a, [RAM_loc_006D => READ RAM_loc_006D]
PRG0:DD6E  F0 0C         beq PRG0_loc_DD7C => TARGET PRG0_loc_DD7C"),
    (0xDD70, "\
PRG0:DD70  AA            mov x, a
PRG0:DD71  A0 03         li  y, 3
PRG0:DD73  A9 4E         li  a, 0x4E
PRG0:DD75  20 40 D0      jsr PRG0_loc_D040 => TARGET PRG0_loc_D040"),
    (0xDD78, "\
PRG0:DD78  A9 00         li  a, 0
PRG0:DD7A  85 6D         st  a, [RAM_loc_006D => WRITE RAM_loc_006D]"),
    (0xDD7C, "\
                    PRG0_loc_DD7C:
PRG0:DD7C  A5 71         ld  a, [RAM_loc_0071 => READ RAM_loc_0071]
PRG0:DD7E  F0 0C         beq PRG0_loc_DD8C => TARGET PRG0_loc_DD8C"),
    (0xDD80, "\
PRG0:DD80  AA            mov x, a
PRG0:DD81  A0 03         li  y, 3
PRG0:DD83  A9 6E         li  a, 0x6E
PRG0:DD85  20 40 D0      jsr PRG0_loc_D040 => TARGET PRG0_loc_D040"),
    (0xDD88, "\
PRG0:DD88  A9 00         li  a, 0
PRG0:DD8A  85 71         st  a, [RAM_loc_0071 => WRITE RAM_loc_0071]"),
    (0xDD8C, "\
                    PRG0_loc_DD8C:
PRG0:DD8C  A5 75         ld  a, [RAM_loc_0075 => READ RAM_loc_0075]
PRG0:DD8E  F0 0C         beq PRG0_loc_DD9C => TARGET PRG0_loc_DD9C"),
    (0xDD90, "\
PRG0:DD90  AA            mov x, a
PRG0:DD91  A0 07         li  y, 7
PRG0:DD93  A9 73         li  a, 0x73
PRG0:DD95  20 40 D0      jsr PRG0_loc_D040 => TARGET PRG0_loc_D040"),
    (0xDD98, "\
PRG0:DD98  A9 00         li  a, 0
PRG0:DD9A  85 75         st  a, [RAM_loc_0075 => WRITE RAM_loc_0075]"),
    (0xDD9C, "\
                    PRG0_loc_DD9C:
PRG0:DD9C  AD 70 07      ld  a, [RAM_loc_0770 => READ RAM_loc_0770]
PRG0:DD9F  F0 0D         beq PRG0_loc_DDAE => TARGET PRG0_loc_DDAE"),
    (0xDDA1, "\
PRG0:DDA1  AE 5F 07      ld  x, [RAM_loc_075F => READ RAM_loc_075F]
PRG0:DDA4  A0 53         li  y, 0x53
PRG0:DDA6  20 57 D0      jsr PRG0_loc_D057 => TARGET PRG0_loc_D057"),
    (0xDDA9, "\
PRG0:DDA9  A9 00         li  a, 0
PRG0:DDAB  8D 70 07      st  a, [RAM_loc_0770 => WRITE RAM_loc_0770]"),
    (0xDDAE, "\
                    PRG0_loc_DDAE:
PRG0:DDAE  AD 73 07      ld  a, [RAM_loc_0773 => READ RAM_loc_0773]
PRG0:DDB1  F0 10         beq PRG0_loc_DDC3 => TARGET PRG0_loc_DDC3"),
    (0xDDB3, "\
PRG0:DDB3  A6 29         ld  x, [RAM_loc_0029 => READ RAM_loc_0029]
PRG0:DDB5  BD 71 07      ld  a, [RAM_loc_0771 + x]
PRG0:DDB8  AA            mov x, a
PRG0:DDB9  A0 59         li  y, 0x59
PRG0:DDBB  20 57 D0      jsr PRG0_loc_D057 => TARGET PRG0_loc_D057"),
    (0xDDBE, "\
PRG0:DDBE  A9 00         li  a, 0
PRG0:DDC0  8D 73 07      st  a, [RAM_loc_0773 => WRITE RAM_loc_0773]"),
    (0xDDC3, "\
                    PRG0_loc_DDC3:
PRG0:DDC3  A5 7D         ld  a, [RAM_loc_007D => READ RAM_loc_007D]
PRG0:DDC5  F0 0C         beq PRG0_loc_DDD3 => TARGET PRG0_loc_DDD3"),
    (0xDDC7, "\
PRG0:DDC7  AA            mov x, a
PRG0:DDC8  A0 03         li  y, 3
PRG0:DDCA  A9 7B         li  a, 0x7B
PRG0:DDCC  20 40 D0      jsr PRG0_loc_D040 => TARGET PRG0_loc_D040"),
    (0xDDCF, "\
PRG0:DDCF  A9 00         li  a, 0
PRG0:DDD1  85 7D         st  a, [RAM_loc_007D => WRITE RAM_loc_007D]"),
    (0xDDD3, "\
                    PRG0_loc_DDD3:
PRG0:DDD3  A5 58         ld  a, [RAM_loc_0058 => READ RAM_loc_0058]
PRG0:DDD5  D0 4E         bne PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDDD7, "\
PRG0:DDD7  A5 4A         ld  a, [RAM_loc_004A => READ RAM_loc_004A]
PRG0:DDD9  D0 4A         bne PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDDDB, "\
PRG0:DDDB  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DDDD  29 08         and a, 8
PRG0:DDDF  F0 44         beq PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDDE1, "\
PRG0:DDE1  C6 42         dec [RAM_loc_0042 => READ+WRITE RAM_loc_0042]
PRG0:DDE3  D0 40         bne PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDDE5, "\
PRG0:DDE5  A9 3C         li  a, 0x3C
PRG0:DDE7  85 42         st  a, [RAM_loc_0042 => WRITE RAM_loc_0042]
PRG0:DDE9  85 43         st  a, [RAM_loc_0043 => WRITE RAM_loc_0043]
PRG0:DDEB  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:DDED  05 92         or  a, [RAM_loc_0092 => READ RAM_loc_0092]
PRG0:DDEF  F0 34         beq PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDDF1, "\
PRG0:DDF1  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:DDF3  D0 07         bne PRG0_loc_DDFC => TARGET PRG0_loc_DDFC"),
    (0xDDF5, "\
PRG0:DDF5  C6 92         dec [RAM_loc_0092 => READ+WRITE RAM_loc_0092]
PRG0:DDF7  C6 41         dec [RAM_loc_0041 => READ+WRITE RAM_loc_0041]
PRG0:DDF9  4C 25 DE      jmp PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDDFC, "\
                    PRG0_loc_DDFC:
PRG0:DDFC  C6 41         dec [RAM_loc_0041 => READ+WRITE RAM_loc_0041]
PRG0:DDFE  A5 92         ld  a, [RAM_loc_0092 => READ RAM_loc_0092]
PRG0:DE00  D0 23         bne PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDE02, "\
PRG0:DE02  A5 41         ld  a, [RAM_loc_0041 => READ RAM_loc_0041]
PRG0:DE04  C9 1F         cmp a, 0x1F
PRG0:DE06  B0 1D         bcs PRG0_loc_DE25 => TARGET PRG0_loc_DE25"),
    (0xDE08, "\
PRG0:DE08  A9 FF         li  a, 0xFF
PRG0:DE0A  85 B9         st  a, [RAM_loc_00B9 => WRITE RAM_loc_00B9]
PRG0:DE0C  85 A5         st  a, [RAM_loc_00A5 => WRITE RAM_loc_00A5]
PRG0:DE0E  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DE11  A9 23         li  a, 0x23
PRG0:DE13  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE16  A9 C6         li  a, 0xC6
PRG0:DE18  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE1B  A9 C0         li  a, 0xC0
PRG0:DE1D  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DE20  A9 30         li  a, 0x30
PRG0:DE22  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]"),
    (0xDE25, "\
                    PRG0_loc_DE25:
PRG0:DE25  A9 06         li  a, 6
PRG0:DE27  85 00         st  a, [RAM_loc_0000 => WRITE RAM_loc_0000]
PRG0:DE29  A5 5F         ld  a, [RAM_loc_005F => READ RAM_loc_005F]"),
    (0xDE2B, "\
                    PRG0_loc_DE2B:
PRG0:DE2B  C5 5E         cmp a, [RAM_loc_005E => READ RAM_loc_005E]
PRG0:DE2D  F0 73         beq PRG0_loc_DEA2 => TARGET PRG0_loc_DEA2"),
    (0xDE2F, "\
PRG0:DE2F  A8            mov y, a
PRG0:DE30  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DE33  B9 00 05      ld  a, [RAM_loc_0500 + y]
PRG0:DE36  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE39  B9 15 05      ld  a, [RAM_loc_0515 + y]
PRG0:DE3C  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE3F  BE 2A 05      ld  x, [RAM_loc_052A + y]
PRG0:DE42  BD 71 86      ld  a, [PRG0_loc_8671 + x]
PRG0:DE45  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DE48  BD 5A 87      ld  a, [PRG0_loc_875A + x]
PRG0:DE4B  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DE4E  B9 00 05      ld  a, [RAM_loc_0500 + y]
PRG0:DE51  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE54  B9 15 05      ld  a, [RAM_loc_0515 + y]
PRG0:DE57  09 20         or  a, 0x20
PRG0:DE59  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE5C  BD 1C 87      ld  a, [PRG0_loc_871C + x]
PRG0:DE5F  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DE62  BD 98 87      ld  a, [PRG0_loc_8798 + x]
PRG0:DE65  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DE68  B9 00 05      ld  a, [RAM_loc_0500 + y]
PRG0:DE6B  09 03         or  a, 3
PRG0:DE6D  AA            mov x, a
PRG0:DE6E  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE71  B9 3F 05      ld  a, [RAM_loc_053F + y]
PRG0:DE74  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE77  AD 07 20      ld  a, [PPU_DATA => READ PPU_DATA]
PRG0:DE7A  AD 07 20      ld  a, [PPU_DATA => READ PPU_DATA]
PRG0:DE7D  39 54 05      and a, [RAM_loc_0554 + y]
PRG0:DE80  19 69 05      or  a, [RAM_loc_0569 + y]
PRG0:DE83  48            psh a
PRG0:DE84  8E 06 20      st  x, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE87  B9 3F 05      ld  a, [RAM_loc_053F + y]
PRG0:DE8A  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DE8D  68            pul a
PRG0:DE8E  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DE91  C8            inc y
PRG0:DE92  98            mov a, y
PRG0:DE93  C9 15         cmp a, 0x15
PRG0:DE95  90 02         bcc PRG0_loc_DE99 => TARGET PRG0_loc_DE99"),
    (0xDE97, "\
PRG0:DE97  A9 00         li  a, 0"),
    (0xDE99, "\
                    PRG0_loc_DE99:
PRG0:DE99  85 5F         st  a, [RAM_loc_005F => WRITE RAM_loc_005F]
PRG0:DE9B  C6 00         dec [RAM_loc_0000 => READ+WRITE RAM_loc_0000]
PRG0:DE9D  F0 03         beq PRG0_loc_DEA2 => TARGET PRG0_loc_DEA2"),
    (0xDE9F, "\
PRG0:DE9F  4C 2B DE      jmp PRG0_loc_DE2B => TARGET PRG0_loc_DE2B"),
    (0xDEA2, "\
                    PRG0_loc_DEA2:
PRG0:DEA2  A5 81         ld  a, [RAM_loc_0081 => READ RAM_loc_0081]
PRG0:DEA4  F0 18         beq PRG0_loc_DEBE => TARGET PRG0_loc_DEBE"),
    (0xDEA6, "\
PRG0:DEA6  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DEA9  A9 3F         li  a, 0x3F
PRG0:DEAB  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DEAE  A9 00         li  a, 0
PRG0:DEB0  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DEB3  A9 0E         li  a, 14
PRG0:DEB5  C6 81         dec [RAM_loc_0081 => READ+WRITE RAM_loc_0081]
PRG0:DEB7  F0 02         beq PRG0_loc_DEBB => TARGET PRG0_loc_DEBB"),
    (0xDEB9, "\
PRG0:DEB9  A9 20         li  a, 0x20"),
    (0xDEBB, "\
                    PRG0_loc_DEBB:
PRG0:DEBB  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]"),
    (0xDEBE, "\
                    PRG0_loc_DEBE:
PRG0:DEBE  AD 76 07      ld  a, [RAM_loc_0776 => READ RAM_loc_0776]
PRG0:DEC1  F0 3C         beq PRG0_loc_DEFF => TARGET PRG0_loc_DEFF"),
    (0xDEC3, "\
PRG0:DEC3  C6 1E         dec [RAM_loc_001E => READ+WRITE RAM_loc_001E]
PRG0:DEC5  D0 38         bne PRG0_loc_DEFF => TARGET PRG0_loc_DEFF"),
    (0xDEC7, "\
PRG0:DEC7  A9 06         li  a, 6
PRG0:DEC9  85 1E         st  a, [RAM_loc_001E => WRITE RAM_loc_001E]
PRG0:DECB  A4 1D         ld  y, [RAM_loc_001D => READ RAM_loc_001D]
PRG0:DECD  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DED0  A9 3F         li  a, 0x3F
PRG0:DED2  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DED5  A9 0F         li  a, 15
PRG0:DED7  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DEDA  B9 A6 88      ld  a, [PRG0_loc_88A6 + y]
PRG0:DEDD  48            psh a
PRG0:DEDE  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DEE1  A9 3F         li  a, 0x3F
PRG0:DEE3  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DEE6  A9 1F         li  a, 0x1F
PRG0:DEE8  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DEEB  68            pul a
PRG0:DEEC  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DEEF  C8            inc y
PRG0:DEF0  C8            inc y
PRG0:DEF1  C8            inc y
PRG0:DEF2  C8            inc y
PRG0:DEF3  98            mov a, y
PRG0:DEF4  4A            shr a
PRG0:DEF5  4A            shr a
PRG0:DEF6  CD 95 88      cmp a, [PRG0_loc_8895 => READ PRG0_loc_8895]
PRG0:DEF9  90 02         bcc PRG0_loc_DEFD => TARGET PRG0_loc_DEFD"),
    (0xDEFB, "\
PRG0:DEFB  A0 00         li  y, 0"),
    (0xDEFD, "\
                    PRG0_loc_DEFD:
PRG0:DEFD  84 1D         st  y, [RAM_loc_001D => WRITE RAM_loc_001D]"),
    (0xDEFF, "\
                    PRG0_loc_DEFF:
PRG0:DEFF  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DF01  29 04         and a, 4
PRG0:DF03  F0 14         beq PRG0_loc_DF19 => TARGET PRG0_loc_DF19"),
    (0xDF05, "\
PRG0:DF05  A9 17         li  a, 0x17
PRG0:DF07  8D 00 02      st  a, [RAM_loc_0200 => WRITE RAM_loc_0200]
PRG0:DF0A  A9 F8         li  a, 0xF8
PRG0:DF0C  8D 01 02      st  a, [RAM_loc_0201 => WRITE RAM_loc_0201]
PRG0:DF0F  A9 20         li  a, 0x20
PRG0:DF11  8D 02 02      st  a, [RAM_loc_0202 => WRITE RAM_loc_0202]
PRG0:DF14  A9 F8         li  a, 0xF8
PRG0:DF16  8D 03 02      st  a, [RAM_loc_0203 => WRITE RAM_loc_0203]"),
    (0xDF19, "\
                    PRG0_loc_DF19:
PRG0:DF19  A9 00         li  a, 0
PRG0:DF1B  8D 03 20      st  a, [PPU_SPR_ADDR => WRITE PPU_SPR_ADDR]
PRG0:DF1E  A9 02         li  a, 2
PRG0:DF20  8D 14 40      st  a, [SPR_DMA => WRITE SPR_DMA]
PRG0:DF23  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DF26  A9 00         li  a, 0
PRG0:DF28  8D 05 20      st  a, [PPU_SCROLL_REG => WRITE PPU_SCROLL_REG]
PRG0:DF2B  8D 05 20      st  a, [PPU_SCROLL_REG => WRITE PPU_SCROLL_REG]
PRG0:DF2E  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:DF30  29 FE         and a, 0xFE
PRG0:DF32  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]
PRG0:DF35  A5 12         ld  a, [RAM_loc_0012 => READ RAM_loc_0012]
PRG0:DF37  09 18         or  a, 0x18
PRG0:DF39  85 12         st  a, [RAM_loc_0012 => WRITE RAM_loc_0012]
PRG0:DF3B  8D 01 20      st  a, [PPU_CTRL_REG2 => WRITE PPU_CTRL_REG2]
PRG0:DF3E  A5 14         ld  a, [RAM_loc_0014 => READ RAM_loc_0014]
PRG0:DF40  29 04         and a, 4
PRG0:DF42  D0 0F         bne PRG0_loc_DF53 => TARGET PRG0_loc_DF53"),
    (0xDF44, "\
PRG0:DF44  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:DF46  29 FE         and a, 0xFE
PRG0:DF48  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:DF4A  20 A1 D8      jsr PRG0_loc_D8A1 => TARGET PRG0_loc_D8A1"),
    (0xDF4D, "\
PRG0:DF4D  20 A4 DB      jsr PRG0_loc_DBA4 => TARGET PRG0_loc_DBA4"),
    (0xDF50, "\
PRG0:DF50  4C 8B DF      jmp PRG0_loc_DF8B => TARGET PRG0_loc_DF8B"),
    (0xDF53, "\
                    PRG0_loc_DF53:
PRG0:DF53  A9 20         li  a, 0x20
PRG0:DF55  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DF58  A9 7F         li  a, 0x7F
PRG0:DF5A  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DF5D  A9 F8         li  a, 0xF8
PRG0:DF5F  8D 07 20      st  a, [PPU_DATA => WRITE PPU_DATA]
PRG0:DF62  A9 00         li  a, 0
PRG0:DF64  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DF67  8D 06 20      st  a, [PPU_ADDRESS => WRITE PPU_ADDRESS]
PRG0:DF6A  20 A1 D8      jsr PRG0_loc_D8A1 => TARGET PRG0_loc_D8A1"),
    (0xDF6D, "\
PRG0:DF6D  20 A4 DB      jsr PRG0_loc_DBA4 => TARGET PRG0_loc_DBA4"),
    (0xDF70, "\
                    PRG0_loc_DF70:
PRG0:DF70  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DF73  29 40         and a, 0x40
PRG0:DF75  D0 F9         bne PRG0_loc_DF70 => TARGET PRG0_loc_DF70"),
    (0xDF77, "\
                    PRG0_loc_DF77:
PRG0:DF77  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DF7A  29 40         and a, 0x40
PRG0:DF7C  F0 F9         beq PRG0_loc_DF77 => TARGET PRG0_loc_DF77"),
    (0xDF7E, "\
PRG0:DF7E  AD 02 20      ld  a, [PPU_STATUS => READ PPU_STATUS]
PRG0:DF81  A5 10         ld  a, [RAM_loc_0010 => READ RAM_loc_0010]
PRG0:DF83  8D 05 20      st  a, [PPU_SCROLL_REG => WRITE PPU_SCROLL_REG]
PRG0:DF86  A9 00         li  a, 0
PRG0:DF88  8D 05 20      st  a, [PPU_SCROLL_REG => WRITE PPU_SCROLL_REG]"),
    (0xDF8B, "\
                    PRG0_loc_DF8B:
PRG0:DF8B  A5 11         ld  a, [RAM_loc_0011 => READ RAM_loc_0011]
PRG0:DF8D  09 80         or  a, 0x80
PRG0:DF8F  85 11         st  a, [RAM_loc_0011 => WRITE RAM_loc_0011]
PRG0:DF91  8D 00 20      st  a, [PPU_CTRL_REG1 => WRITE PPU_CTRL_REG1]"),
    (0xDF94, "\
                    PRG0_loc_DF94:
PRG0:DF94  68            pul a
PRG0:DF95  A8            mov y, a
PRG0:DF96  68            pul a
PRG0:DF97  AA            mov x, a
PRG0:DF98  68            pul a
PRG0:DF99  40            rti "),
    (0xDF9A, "\
                    VEC_IRQ:
PRG0:DF9A  40            rti "),
    (0xDF9B, "\
PRG0:DF9B [8101 unexplored byte(s)]
PRG0:DF9B 01 20 19 FA FA FA FA FA FA FA FA FA FA FA FA FA
PRG0:DFAB FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA
PRG0:DFBB FA FA FA FA FA FA 2D 2D 2D FA 0E 21 18 0D 1E 1C
PRG0:DFCB FA 16 1E 1C 12 0C FA 1D 0E 1C 1D FA 25 25 25 FA
PRG0:DFDB FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA
PRG0:DFEB FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA
PRG0:DFFB FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA
PRG0:E00B FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA FA
          ..."),
    (0xFF40, "\
                    PRG0_loc_FF40:
PRG0:FF40  A9 12         li  a, 0x12
PRG0:FF42  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFF45, "\
PRG0:FF45  20 1E C7      jsr PRG0_loc_C71E => TARGET PRG0_loc_C71E"),
    (0xFF48, "\
PRG0:FF48  A9 10         li  a, 0x10
PRG0:FF4A  4C 73 FF      jmp PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFF4D, "\
                    PRG0_loc_FF4D:
PRG0:FF4D  A9 01         li  a, 1
PRG0:FF4F  D0 08         bne PRG0_loc_FF59 => TARGET PRG0_loc_FF59"),
    (0xFF51, "\
                    PRG0_loc_FF51:
PRG0:FF51  A9 02         li  a, 2
PRG0:FF53  C0 80         cmp y, 0x80
PRG0:FF55  B0 02         bcs PRG0_loc_FF59 => TARGET PRG0_loc_FF59"),
    (0xFF57, "\
PRG0:FF57  A9 03         li  a, 3"),
    (0xFF59, "\
                    PRG0_loc_FF59:
PRG0:FF59  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFF5C, "\
PRG0:FF5C  20 00 80      jsr PRG0_loc_8000 => TARGET PRG0_loc_8000"),
    (0xFF5F, "\
PRG0:FF5F  A9 00         li  a, 0
PRG0:FF61  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFF64, "\
PRG0:FF64  60            rts "),
    (0xFF65, "\
                    PRG0_loc_FF65:
PRG0:FF65  A9 01         li  a, 1
PRG0:FF67  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFF6A, "\
PRG0:FF6A  20 6B 80      jsr PRG0_loc_806B => TARGET PRG0_loc_806B"),
    (0xFF6D, "\
PRG0:FF6D  A9 00         li  a, 0
PRG0:FF6F  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFF72, "\
PRG0:FF72  60            rts "),
    (0xFF73, "\
                    PRG0_loc_FF73:
PRG0:FF73  85 DA         st  a, [RAM_loc_00DA => WRITE RAM_loc_00DA]
PRG0:FF75  86 DB         st  x, [RAM_loc_00DB => WRITE RAM_loc_00DB]
PRG0:FF77  48            psh a
PRG0:FF78  29 03         and a, 3
PRG0:FF7A  85 DC         st  a, [RAM_loc_00DC => WRITE RAM_loc_00DC]
PRG0:FF7C  68            pul a
PRG0:FF7D  48            psh a
PRG0:FF7E  4A            shr a
PRG0:FF7F  4A            shr a
PRG0:FF80  05 DC         or  a, [RAM_loc_00DC => READ RAM_loc_00DC]
PRG0:FF82  AA            mov x, a
PRG0:FF83  68            pul a
PRG0:FF84  09 0C         or  a, 12
PRG0:FF86  9D 8C FF      st  a, [PRG0_loc_FF8C + x]
PRG0:FF89  A6 DB         ld  x, [RAM_loc_00DB => READ RAM_loc_00DB]
PRG0:FF8B  60            rts "),
    (0xFF8C, "\
PRG0:FF8C [64 unexplored byte(s)]
PRG0:FF8C 0C 0D 0E 0F 1C 1D 1E 1F 2C 2D 2E 2F 3C 3D 3E 3F
PRG0:FF9C 4C 4D 4E 4F 5C 5D 5E 5F 6C 6D 6E 6F 7C 7D 7E 7F
PRG0:FFAC 8C 8D 8E 8F 9C 9D 9E 9F AC AD AE AF BC BD BE BF
PRG0:FFBC CC CD CE CF DC DD DE DF EC ED EE EF FC FD FE FF"),
    (0xFFCC, "\
                    VEC_RESET:
PRG0:FFCC  78            set i
PRG0:FFCD  D8            clr d
PRG0:FFCE  B8            clr v
PRG0:FFCF  18            clr c
PRG0:FFD0  A2 FF         li  x, 0xFF
PRG0:FFD2  9A            mov s, x
PRG0:FFD3  A9 00         li  a, 0
PRG0:FFD5  20 73 FF      jsr PRG0_loc_FF73 => TARGET PRG0_loc_FF73"),
    (0xFFD8, "\
PRG0:FFD8  4C 6B 80      jmp PRG0_loc_806B => TARGET PRG0_loc_806B"),
    (0xFFDB, "\
PRG0:FFDB [31 unexplored byte(s)]
PRG0:FFDB 40 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
PRG0:FFEB 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00"),
    (0xFFFA, "\
VEC_NMI_PTR: ; 2 byte(s), type u16 ptr to code
PRG0:FFFA  0xDBED"),
    (0xFFFC, "\
VEC_RESET_PTR: ; 2 byte(s), type u16 ptr to code
PRG0:FFFC  0xFFCC"),
    (0xFFFE, "\
VEC_IRQ_PTR: ; 2 byte(s), type u16 ptr to code
PRG0:FFFE  0xDF9A"),
];