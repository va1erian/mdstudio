; if saves
; The save memory of the cartridge: 8 KiB on the odd bytes from $200001 on, as the
; header says (jgenesis genesis-components/src/cartridge/external.rs). A cartridge with
; at most 2 MB of ROM has it there all the time (the same crate's cartridge.rs,
; `ram_start_past_rom`).

; (at) -> d0
hal_read_save:
    jsr save_address
    moveq #0,d0
    move.b (a0),d0
    rts

; (at, value)
hal_write_save:
    jsr save_address
    move.b (rt_args+3).w,(a0)
    rts

; a0: the byte named by the first argument.
save_address:
    moveq #0,d0
    move.w (rt_args).w,d0
    andi.w #SAVE_LAST,d0
    add.w d0,d0
    lea (SAVE_RAM).l,a0
    adda.l d0,a0
    rts
; end if
