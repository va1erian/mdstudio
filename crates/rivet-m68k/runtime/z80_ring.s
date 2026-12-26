; How the Z80 fills the ring, for z80.s: with a sample at any pitch, alone or on top of
; the drum that is there already.
;
; The ring has blocks of 16. What fills one is decided at its beginning: `border` jumps
; to it. If there is a drum, its samples go into the block first (z80_drum.s).
;
; A sample ends where a page does, so only a carry out of L needs a closer look, and
; then a slot of its own: `turn`. Slots with that carry end early, with one sample or
; two. The program is written out for each case, for there is no cycle left to
; decide anything in: `mixed` takes all 336 if it has to clip twice and ends a block.

BLOCK       equ 16

border:
    at FILL
    jp block

; ---- Alone ----

block:
    at FILL+10
    ld iy,plain
    jp plain_pair
plain:
    at FILL
    wait FILL+24
    jp plain_pair
plain_pair:
    ld e,(hl)
    ld a,(de)
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
plain_1_step:
    adc a,0
    ld l,a
    jr c,plain_turn_1
    ld e,(hl)
    ld a,(de)
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
plain_2_step:
    adc a,0
    ld l,a
    jr c,plain_turn_2
    ld a,c
    and BLOCK-1
    jr z,plain_border
    finish
plain_border:
    ld iy,border
    finish
plain_turn_1:
    ld iy,turn_plain_one
    finish
plain_turn_2:
    ld iy,turn_plain
    finish

; The second of two, after a turn.
plain_one:
    at FILL
    ld e,(hl)
    ld a,(de)
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
plain_one_step:
    adc a,0
    ld l,a
    jr c,plain_turn_2_again
    ld iy,plain
    ld a,c
    and BLOCK-1
    jr z,plain_one_border
    finish
plain_one_border:
    ld iy,border
    finish
plain_turn_2_again:
    ld iy,turn_plain
    finish

; ---- On top of the drum ----

mixed:
    at FILL
    ld e,(hl)
    ld a,(de)
    ld e,a
    ld a,(bc)
    add a,e
    jp pe,clip_1
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
mixed_1_step:
    adc a,0
    ld l,a
    jr c,mixed_turn_1
    ld e,(hl)
    ld a,(de)
    ld e,a
    ld a,(bc)
    add a,e
    jp pe,clip_2
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
mixed_2_step:
    adc a,0
    ld l,a
    jr c,mixed_turn_2
    ld a,c
    and BLOCK-1
    jr z,mixed_border
    finish
mixed_border:
    ld iy,border
    finish
mixed_turn_1:
    ld iy,turn_mixed_one
    finish
mixed_turn_2:
    ld iy,turn_mixed
    finish

; Too much for the DAC: it gets the most or the least there is.
clip_2:
    sbc a,a                             ; carry is set if both were below 0
    xor $7F
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
clipped_2_step:
    adc a,0
    ld l,a
    jr c,clipped_turn_2
    ld a,c
    and BLOCK-1
    jr z,clipped_border
    finish
clipped_border:
    ld iy,border
    finish
clipped_turn_2:
    ld iy,turn_mixed
    finish
clip_1:
    sbc a,a                             ; carry is set if both were below 0
    xor $7F
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
clipped_1_step:
    adc a,0
    ld l,a
    jr c,clipped_turn_1
    ld e,(hl)
    ld a,(de)
    ld e,a
    ld a,(bc)
    add a,e
    jp pe,clip_2_late
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
mixed_2_late_step:
    adc a,0
    ld l,a
    jr c,late_turn_2
    ld a,c
    and BLOCK-1
    jr z,late_border
    finish
late_border:
    ld iy,border
    finish
clipped_turn_1:
    ld iy,turn_mixed_one
    finish
late_turn_2:
    ld iy,turn_mixed
    finish
clip_2_late:
    sbc a,a                             ; carry is set if both were below 0
    xor $7F
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
clipped_2_late_step:
    adc a,0
    ld l,a
    jr c,twice_turn_2
    ld a,c
    and BLOCK-1
    jr z,twice_border
    finish
twice_border:
    ld iy,border
    finish
twice_turn_2:
    ld iy,turn_mixed
    finish

mixed_one:
    at FILL
    ld e,(hl)
    ld a,(de)
    ld e,a
    ld a,(bc)
    add a,e
    jp pe,clip_one
    ld (bc),a
    wait FILL+57
    jp stored_one
clip_one:
    sbc a,a
    xor $7F
    ld (bc),a
    jp stored_one
stored_one:
    inc c
    exx
    add hl,de
    exx
    ld a,l
mixed_one_step:
    adc a,0
    ld l,a
    jr c,one_turn_2
    ld iy,mixed
    ld a,c
    and BLOCK-1
    jr z,one_border
    finish
one_border:
    ld iy,border
    finish
one_turn_2:
    ld iy,turn_mixed
    finish

; ---- The end of a page, a bank or the sample ----

turn_plain_one:
    at FILL
    ld iy,plain_one
    wait FILL+56
    jp turn
turn_mixed_one:
    at FILL
    ld iy,mixed_one
    wait FILL+56
    jp turn
turn_plain:
    at FILL
    ld iy,border
    ld a,c
    and BLOCK-1
    jp z,turn_to_border
    ld iy,plain
    wait FILL+56
    jp turn
turn_mixed:
    at FILL
    ld iy,border
    ld a,c
    and BLOCK-1
    jp z,turn_to_border
    ld iy,mixed
    wait FILL+56
    jp turn
turn_to_border:
    wait FILL+56
    jp turn
turn:
    inc h
    ld a,h
last_page:
    cp 0
    jp z,at_end
    finish
at_end:
    ld (then),iy
    ld iy,(after)
    finish

; It goes on some bytes further back.
again:
    at FILL
    ld a,l
jump_low:
    add a,0
    ld l,a
    ld a,h
jump_high:
    adc a,0
    ld h,a
    ld iy,(then)
    finish

; It goes on in the next bank.
next_bank:
    at FILL
    ld h,$80
    ld a,(bank)
    inc a
    ld (bank),a
    ld iy,set_bank
    ld a,(parts)
    dec a
    ld (parts),a
    jp z,last_bank
    finish
last_bank:
    ld a,(M_LAST)
    ld (last_page+1),a
    ld a,<over
    ld (after),a
    ld a,>over
    ld (after+1),a
    finish

; It is over: from now on it stands still, on a byte that is silent.
over:
    at FILL
    ld hl,SILENCE
    xor a
    ld (playing),a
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
    ld d,a
    ld e,a
    exx
    ld iy,(then)
    finish
