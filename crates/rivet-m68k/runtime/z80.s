; The program of the Z80, in a game that has samples: it plays two of them through the
; DAC of the YM2612, one at any pitch and a drum at its own, and passes on what the
; 68000 wants written to that chip. The 68000 never writes there itself, as the two
; share one address register.
;
; Time goes by in slots of SLOT cycles. Each begins with a sample for the DAC out of
; a ring of 256, and has time for one thing more: something for the ring, which is
; `iy` (z80_ring.s, z80_drum.s), or one of the other things in turn, which is `ix`.
; `samples/asm.rs` counts cycles along every path, so that `finish` ends all slots at
; the same time.
;
; HL  = the next byte of the sample         HL' = the fraction of it
; D   = the page of the volume, E is free   DE' = the fraction of a step
; BC  = where the ring is filled            BC' = where it is emptied
; I   = slots until the ROM may be read
;
; Cycles: Zilog, "Z80 CPU User Manual". Addresses: jgenesis genesis-core/src/bus.rs.

YM_ADDRESS  equ $4000
YM_VALUE    equ $4001
YM_ADDRESS2 equ $4002
YM_VALUE2   equ $4003
BANK        equ $6000           ; bits 15 to 23 of the window at $8000, lowest first
DAC         equ $2A

; After a value the chip is busy for 32 of its cycles, which are 90 here (jgenesis
; genesis-components/src/ym2612.rs, `busy_cycles_remaining`). With one more, `listen`
; takes a whole slot.
BUSY        equ 91
; What a slot has taken when `ix` and `iy` are called.
TURN        equ 99
FILL        equ 85
; The samples kept ahead: more than the slots of a blank, and those that go by while
; a new note is set up right after it.
AHEAD       equ 72
; The samples between two looks at how far a volume has fallen (`FALL` in data.rs).
TICK        equ 32

    jp init

    org $38
; The picture has ended. The 68000 may now have the VDP copy from the ROM, which would
; stop this processor for as long if it looked there: it lives on the ring. Interrupts
; stay off until that is over, or the same one would come again.
    push af
    ld a,(blank_slots)
    ld i,a
    pop af
    ret

init:
    di
    im 1
    ld sp,STACK
    ld a,DAC
    ld (YM_ADDRESS),a
    xor a
    ld i,a
    ld bc,RING
    ld hl,0
    ld de,0
    exx
    ld bc,RING
    ld hl,SILENCE
    ld d,VOLUMES_PAGE
    ld ix,listen
    ld iy,border
    ei

; Samples have a sign here, as only so the processor notices when two are too much.
slot:
    at 0
    exx
    ld a,(bc)
    xor $80
    ld (YM_VALUE),a
    ld a,i
    jr nz,blank
    ld a,c
    inc c
    exx
    sub c
    cp 0-AHEAD
    jr c,others
    jp (iy)
others:
    ld a,i                              ; only to be as late as from a blank
    jp (ix)
blank:
    inc c
    exx
    dec a
    ld i,a
    jr z,awake
    wait TURN-8
    jp (ix)
awake:
    ei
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

; New notes begin where a block of the ring does. They are looked for again until they
; have, as both kinds want the same place.
heard:
    ld a,(page)
    ld d,a
    ld a,(M_STRIKE)
    or a
    jp nz,struck
    ld a,(B_STRIKE)
    or a
    jp nz,beaten
    ld ix,changes
    finish
struck:
    ld a,<strike
    ld (border+1),a
    ld a,>strike
    ld (border+2),a
    finish
beaten:
    ld a,<beat
    ld (border+1),a
    ld a,>beat
    ld (border+2),a
    finish

changes:
    at TURN
    ld a,(M_TUNE)
    or a
    jp nz,tuned
    ld a,(B_TUNE)
    or a
    jp nz,drum_tuned
    ld a,(M_RELEASE)
    or a
    jp nz,released
    ld a,(B_RELEASE)
    or a
    jp nz,drum_released
    exx
    ld a,c
    exx
ticked:
    sub 0
    cp TICK
    jp nc,tick
    ld ix,listen
    finish
tuned:
    ld ix,tune
    finish
drum_tuned:
    ld ix,drum_tune
    finish
released:
    ld ix,release
    finish
drum_released:
    ld ix,drum_release
    finish
tick:
    ld a,(ticked+1)
    add a,TICK
    ld (ticked+1),a
    ld ix,fall
    finish

; Another volume, and then another pitch.
tune:
    at TURN
    xor a                               ; before anything is looked at, as the
    ld (M_TUNE),a                       ; 68000 may be about to change it again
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
    ld ix,listen
    ld a,(playing)
    or a
    jp z,tuned_silence                  ; which has to stay where it is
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
    ld de,(M_FRACTION)
    exx
    finish
tuned_silence:
    finish

drum_tune:
    at TURN
    xor a
    ld (B_TUNE),a
    ld a,(B_PAGE)
    ld (drum_page),a
    ld (drum_volume_1+1),a
    ld (drum_volume_2+1),a
    ld (drum_volume_3+1),a
    ld (drum_volume_4+1),a
    ld a,$FF
    ld (drum_low),a
    ld (drum_middle),a
    ld ix,listen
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
drum_release:
    at TURN
    xor a
    ld (B_RELEASE),a
    ld a,(B_FALL)
    ld (drum_fall_low+1),a
    ld a,(B_FALL+1)
    ld (drum_fall_middle+1),a
    ld a,(B_FALL+2)
    ld (drum_fall_high+1),a
    ld ix,listen
    finish

; Once for every TICK samples, first the one and then the other. At the bottom they stay,
; as no note falls by more than all volumes at a time.
fall:
    at TURN
    ld ix,drum_fall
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
    finish
fallen:
    ld a,VOLUMES_PAGE
    ld (page),a
    ld d,a
    finish
drum_fall:
    at TURN
    ld ix,listen
    ld a,(drum_low)
drum_fall_low:
    sub 0
    ld (drum_low),a
    ld a,(drum_middle)
drum_fall_middle:
    sbc a,0
    ld (drum_middle),a
    ld a,(drum_page)
drum_fall_high:
    sbc a,0
    cp VOLUMES_PAGE+1
    jp c,drum_fallen
    ld (drum_page),a
    ld (drum_volume_1+1),a
    ld (drum_volume_2+1),a
    ld (drum_volume_3+1),a
    ld (drum_volume_4+1),a
    finish
drum_fallen:
    ld a,VOLUMES_PAGE
    ld (drum_page),a
    ld (drum_volume_1+1),a
    ld (drum_volume_2+1),a
    ld (drum_volume_3+1),a
    ld (drum_volume_4+1),a
    finish

blank_slots:  db 0                      ; how many slots there are in a blank
bank:         db 0
parts:        db 0                      ; banks the sample still goes on in
playing:      db 0                      ; whether it is not over
after:        dw over                   ; `iy` at the end of a bank or the sample,
then:         dw border                 ; and where it goes on from there
source:       dw 0                      ; `hl` while the drum has it
drum_at:      dw 0                      ; and that of the drum meanwhile
mode:         dw block                  ; what fills a block of the ring
level_low:    db 0                      ; the volumes, with their fractions
level_middle: db 0
page:         db VOLUMES_PAGE
drum_low:     db 0
drum_middle:  db 0
drum_page:    db VOLUMES_PAGE
