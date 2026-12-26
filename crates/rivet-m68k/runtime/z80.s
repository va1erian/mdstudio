; The program of the Z80, in a game that has samples: it plays one at a time
; through the DAC of the YM2612, and passes on what the 68000 wants written to that
; chip. The 68000 never writes there itself, as the two share one address register.
;
; Time goes by in slots of SLOT cycles. Each begins with a sample for the DAC out of
; a ring of 256, and has time for one thing more: two more samples for the ring,
; which is `iy`, or one of the other things in turn, which is `ix`. `samples/asm.rs`
; counts cycles along every path, so that `finish` ends all slots at the same time.
;
; HL  = the next byte of the sample         HL' = the fraction of it
; D   = the page of the volume, E is free   DE' = the fraction of a step
; BC  = where the ring is filled            BC' = where it is emptied
;
; Cycles: Zilog, "Z80 CPU User Manual". Addresses: jgenesis genesis-core/src/bus.rs.

YM_ADDRESS  equ $4000
YM_VALUE    equ $4001
YM_ADDRESS2 equ $4002
YM_VALUE2   equ $4003
BANK        equ $6000           ; bits 15 to 23 of the window at $8000, lowest first
DAC         equ $2A

; After a value the chip is busy for 32 of its cycles, which are 90 here (jgenesis
; genesis-components/src/ym2612.rs, `busy_cycles_remaining`).
BUSY        equ 90
; What a slot has taken when `ix` and `iy` are called.
TURN        equ 100
FILL        equ 104
; The samples kept ahead: more than the slots of a blank.
AHEAD       equ 72

    jp init

    org $38
; The picture has ended. The 68000 may now have the VDP copy from the ROM, which would
; stop this processor for as long if it looked there: it lives on the ring. Interrupts
; stay off until that is over, or the same one would come again.
    push af
    ld a,(blank_slots)
    ld (quiet),a
    pop af
    ret

init:
    di
    im 1
    ld sp,STACK
    ld a,DAC
    ld (YM_ADDRESS),a
    ld bc,RING
    ld hl,0
    ld de,0
    exx
    ld bc,RING
    ld hl,SILENCE
    ld d,VOLUMES_PAGE
    ld ix,listen
    ld iy,fill

slot:
    at 0
    exx
    ld a,(bc)
    inc c
    exx
    ld (YM_VALUE),a
    ld a,(quiet)
    or a
    jp nz,blank
    ld a,c
    exx
    sub c
    exx
    cp AHEAD
    jp nc,others
    ei
    jp (iy)
blank:
    dec a
    ld (quiet),a
    wait TURN-8
others:
    jp (ix)

; ---- The ring ----

fill:
    at FILL
    ld a,(hl)
    or a
    jp z,ended_first
    ld e,a
    ld a,(de)
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
first_step:
    adc a,1
    ld l,a
    ld a,h
    adc a,0
    ld h,a
    ld a,(hl)
    or a
    jp z,ended
    ld e,a
    ld a,(de)
    ld (bc),a
    inc c
    exx
    add hl,de
    exx
    ld a,l
second_step:
    adc a,1
    ld l,a
    ld a,h
    adc a,0
    ld h,a
    finish

; A 0 is not a sample but the end. What comes then is some bytes further or back.
ended_first:
    wait FILL+113
ended:
    ld a,l
jump_low:
    add a,<SILENCE_JUMP
    ld l,a
    ld a,h
jump_high:
    adc a,>SILENCE_JUMP
    ld h,a
    ld iy,(after)
    finish

; It went on in the next bank.
next_bank:
    at FILL
    ld a,(bank)
    inc a
    ld (bank),a
    bank
    ld iy,next_part
    finish
next_part:
    at FILL
    ld a,(parts)
    dec a
    ld (parts),a
    jp z,last_part
    ld iy,fill
    finish
last_part:
    ld a,(M_LAST)
    ld (jump_low+1),a
    ld a,(M_LAST+1)
    ld (jump_high+1),a
    ld iy,over
    ld (after),iy
    ld iy,fill
    finish

; It is over, and has gone on in the silence.
over:
    at FILL
    ld a,<SILENCE_JUMP
    ld (jump_low+1),a
    ld a,>SILENCE_JUMP
    ld (jump_high+1),a
    ld iy,fill
    ld (after),iy
    finish

; ---- What the 68000 wants ----

; First what is to be written to the YM2612, until there is nothing more.
listen:
    at TURN
    ld a,(Q_HEAD)
    ld de,(Q_TAIL)
    cp e
    jp z,heard
    ld a,(de)
    inc d
    or a
    jp nz,second_half
    ld a,(de)
    ld (YM_ADDRESS),a
    inc d
    ld a,(de)
    ld (YM_VALUE),a
    mark
    inc e
    ld a,e
    ld (Q_TAIL),a
    ld a,(page)
    ld d,a
    wait BUSY
    ld a,DAC
    ld (YM_ADDRESS),a
    finish
second_half:
    ld a,(de)
    ld (YM_ADDRESS2),a
    inc d
    ld a,(de)
    ld (YM_VALUE2),a
    mark
    inc e
    ld a,e
    ld (Q_TAIL),a
    ld a,(page)
    ld d,a
    wait BUSY
    ld a,DAC
    ld (YM_ADDRESS),a
    finish

heard:
    ld a,(page)
    ld d,a
    ld a,(M_STRIKE)
    or a
    jp nz,struck
    ld a,(M_TUNE)
    or a
    jp nz,tuned
    ld a,(M_RELEASE)
    or a
    jp nz,released
    ld ix,fall
    finish
struck:
    ld ix,strike
    finish
tuned:
    ld ix,listen
    ld (then),ix
    ld ix,tune
    finish
released:
    ld ix,release
    finish

; A new note: first silence, while the bank and the settings change.
strike:
    at TURN
    xor a                               ; before anything is looked at, as the
    ld (M_STRIKE),a                     ; 68000 may be about to change it again
    ld hl,fill
    ld (after),hl
    ld hl,SILENCE
    ld a,<SILENCE_JUMP
    ld (jump_low+1),a
    ld a,>SILENCE_JUMP
    ld (jump_high+1),a
    ld iy,fill
    ld ix,strike_bank
    finish
strike_bank:
    at TURN
    ld a,(M_BANK)
    ld (bank),a
    bank
    ld ix,strike_rest
    finish
strike_rest:
    at TURN
    xor a
    ld (fall_low+1),a
    ld (fall_middle+1),a
    ld (fall_high+1),a
    ld ix,strike_start
    ld (then),ix
    ld ix,tune
    finish
strike_start:
    at TURN
    ld hl,(M_START)
    ld a,(M_JUMP)
    ld (jump_low+1),a
    ld a,(M_JUMP+1)
    ld (jump_high+1),a
    ld a,(M_PARTS)
    ld (parts),a
    ld iy,(M_AFTER)
    ld (after),iy
    ld iy,fill
    ld ix,listen
    finish

; Another pitch and volume.
tune:
    at TURN
    xor a
    ld (M_TUNE),a
    ld a,(M_PAGE)
    ld (page),a
    ld d,a
    ld a,$FF
    ld (level_low),a
    ld (level_middle),a
    ld ix,tune_step
    finish
tune_step:
    at TURN
    ld a,(M_STEP)
    ld (first_step+1),a
    ld (second_step+1),a
    exx
    ld de,(M_FRACTION)
    exx
    ld ix,(then)
    finish

; The note is let go: from now on it falls.
release:
    at TURN
    xor a
    ld (M_RELEASE),a
    ld a,(M_FALL)
    ld (fall_low+1),a
    ld a,(M_FALL+1)
    ld (fall_middle+1),a
    ld a,(M_FALL+2)
    ld (fall_high+1),a
    ld ix,listen
    finish

; Every other turn, so in a quarter of all slots.
fall:
    at TURN
    ld a,(level_low)
fall_low:
    sub 0
    ld (level_low),a
    ld a,(level_middle)
fall_middle:
    sbc a,0
    ld (level_middle),a
    ld a,(page)
fall_high:
    sbc a,0
    cp VOLUMES_PAGE+1
    jp c,fallen
    ld (page),a
    ld d,a
    ld ix,listen
    finish
fallen:
    xor a
    ld (fall_low+1),a
    ld (fall_middle+1),a
    ld (fall_high+1),a
    ld a,VOLUMES_PAGE
    ld (page),a
    ld d,a
    ld ix,listen
    finish

quiet:        db 0                      ; slots until the ROM may be read
blank_slots:  db 0                      ; and how many there are in a blank
bank:         db 0
parts:        db 0                      ; banks the sample still goes on in
after:        dw fill                   ; `iy` after the end
then:         dw listen                 ; `ix` after a change of pitch
level_low:    db 0                      ; the volume, with its fraction
level_middle: db 0
page:         db VOLUMES_PAGE
