; How the Z80 plays a drum, for z80.s. A drum has one byte for each sample of the DAC, so
; it needs no fractions. It begins at a multiple of 16 and ends where a page does.
;
; For each block of the ring it takes four slots, which switch to its bank and back. It
; fills the block before the other sample is added there, so C begins anew at the end.

drum:
    at FILL+10
    ld (source),hl
    ld hl,BANK+1                        ; H is even and L odd: see `set_bank`
drum_bank:
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld hl,(drum_at)
drum_volume_1:
    ld d,VOLUMES_PAGE
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld iy,drum_second
    finish 3
drum_second:
    at FILL
drum_volume_2:
    ld d,VOLUMES_PAGE                   ; the other things have changed it
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld iy,drum_third
    finish 6
drum_third:
    at FILL
drum_volume_3:
    ld d,VOLUMES_PAGE
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld e,(hl)
    inc l
    ld a,(de)
    ld (bc),a
    inc c
    ld iy,drum_fourth
    finish 6
drum_fourth:
    at FILL
drum_volume_4:
    ld d,VOLUMES_PAGE
    ld e,(hl)
    inc hl
    ld a,(de)
    ld (bc),a
    ld a,h
drum_end:
    cp 0
    jp z,drum_last
    ld iy,mixed
    jp drum_close
drum_last:
    ld iy,drum_over
    jp drum_close
drum_close:
    ld (drum_at),hl
    ld hl,BANK+1
own_bank:
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld (hl),h
    ld hl,(source)
    ld a,(page)
    ld d,a
    ld a,c
    and 0-BLOCK
    ld c,a
    finish 1

; That was its last block.
drum_over:
    at FILL
    ld iy,block
    ld (mode),iy
    ld (border+1),iy
    ld iy,mixed
    finish

; A new drum takes the place of the last one.
beat:
    at FILL+10
    xor a
    ld (B_STRIKE),a
    ld (drum_fall_low+1),a
    ld (drum_fall_middle+1),a
    ld (drum_fall_high+1),a
    ld a,(B_END)
    ld (drum_end+1),a
    ld iy,(B_START)
    ld (drum_at),iy
    ld iy,beat_bank
    finish
beat_bank:
    at FILL
    ld a,(B_BANK)
    ld e,a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+0),a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+1),a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+2),a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+3),a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+4),a
    ld iy,beat_bank_rest
    finish
beat_bank_rest:
    at FILL
    ld a,(B_BANK)
    rrca
    rrca
    rrca
    rrca
    rrca
    ld e,a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+5),a
    rrc e
    ld a,$3A
    rla
    ld (drum_bank+6),a
    ld iy,beat_volume
    finish
beat_volume:
    at FILL
    ld a,(B_PAGE)
    ld (drum_page),a
    ld (drum_volume_1+1),a
    ld (drum_volume_2+1),a
    ld (drum_volume_3+1),a
    ld (drum_volume_4+1),a
    ld a,$FF
    ld (drum_low),a
    ld (drum_middle),a
    ld iy,drum
    ld (mode),iy
    ld (border+1),iy
    ld iy,border
    finish
