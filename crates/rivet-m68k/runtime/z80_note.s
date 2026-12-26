; How a note of the sample with a pitch begins, for z80.s, and how the Z80 gets to another
; bank. Meanwhile the ring is not filled, for which there is enough in it.

strike:
    at FILL+10
    xor a                               ; as in `tune`
    ld (M_STRIKE),a
    ld (fall_low+1),a
    ld (fall_middle+1),a
    ld (fall_high+1),a
    ld a,(M_BANK)
    ld (bank),a
    ld a,(M_END)
    ld (last_page+1),a
    ld a,(M_PARTS)
    ld (parts),a
    ld iy,strike_rest
    ld (then),iy
    ld iy,set_bank
    finish
strike_rest:
    at FILL
    ld hl,(M_START)
    ld a,(M_JUMP)
    ld (jump_low+1),a
    ld a,(M_JUMP+1)
    ld (jump_high+1),a
    ld iy,(M_AFTER)
    ld (after),iy
    ld iy,strike_step
    finish
strike_step:
    at FILL
    ld a,1
    ld (playing),a
    ld a,(M_STEP)
    ld (plain_1_step+1),a
    ld (plain_2_step+1),a
    ld (plain_one_step+1),a
    ld (mixed_1_step+1),a
    ld (mixed_2_step+1),a
    ld (mixed_2_late_step+1),a
    ld (clipped_1_step+1),a
    ld (clipped_2_step+1),a
    ld (clipped_2_late_step+1),a
    ld (mixed_one_step+1),a
    exx
    ld hl,0
    ld de,(M_FRACTION)
    exx
    ld iy,strike_volume
    finish
strike_volume:
    at FILL
    ld a,(M_PAGE)
    ld (page),a
    ld d,a
    ld a,$FF
    ld (level_low),a
    ld (level_middle),a
    ld iy,(mode)
    ld (border+1),iy
    ld iy,border
    finish

; An instruction that writes a bit to the bank is `ld (hl),h` for 0 and `ld (hl),l` for
; 1, which are $74 and $75. The two highest bits are 0 in any ROM.
;
; Switches to `bank`, and has the drum switch back to it (`own_bank` in z80_drum.s).
set_bank:
    at FILL
    ld a,(bank)
    bank
    ld iy,set_own_bank
    finish
set_own_bank:
    at FILL
    ld a,(bank)
    ld e,a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+0),a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+1),a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+2),a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+3),a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+4),a
    ld iy,set_own_bank_rest
    finish
set_own_bank_rest:
    at FILL
    ld a,(bank)
    rrca
    rrca
    rrca
    rrca
    rrca
    ld e,a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+5),a
    rrc e
    ld a,$3A
    rla
    ld (own_bank+6),a
    ld iy,(then)
    finish
