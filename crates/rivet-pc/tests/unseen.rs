//! Frames that nobody sees or hears: the program goes on as ever.

mod common;

use common::*;
use rivet_machine::{Machine, Pad};
use rivet_mir::assets::{Canvas, Piece, SpriteImage};
use rivet_mir::{BinOp, GlobalId, HalOp, Program, Stmt, Target, Ty};
use rivet_pc::PcMachine;

/// A square on the canvas, shown once before the first frame ends.
fn square() -> [Stmt; 4] {
    [
        hal(HalOp::CanvasEdge, &[16, 0, 16, 16]),
        hal(HalOp::CanvasEdge, &[0, 16, 0, 0]),
        hal(HalOp::FillCanvas, &[1]),
        hal(HalOp::ShowCanvas, &[1, 2, 2]),
    ]
}

/// Each frame counts itself, logs the count, paints the backdrop with it and
/// shows a sprite further to the right.
fn counting() -> Program {
    let next = bin(BinOp::Add, Ty::U16, global(0), c(1, Ty::U16));
    let paint = Stmt::Hal(None, HalOp::SetColor, vec![c(0, Ty::U8), global(0)]);
    let x = bin(
        BinOp::Mul,
        Ty::I16,
        cast(Ty::I16, global(0)),
        c(16, Ty::I16),
    );
    let args = vec![c(0, Ty::U8), c(0, Ty::U8), x, c(100, Ty::I16), c(0, Ty::U8)];
    let sprite = Stmt::Hal(None, HalOp::Sprite, args);
    let body = vec![
        Stmt::SetGlobal(GlobalId(0), next),
        paint,
        sprite,
        log(cast(Ty::I32, global(0))),
        end_frame(),
    ];
    let mut entry = square().to_vec();
    entry.push(forever(body));
    let mut program = program(vec![func("main", 0, &[], None, entry)]);
    program.globals = vec![scalar("frames", Ty::U16, 0)];
    program.assets.palette = vec![0; 64];
    program.assets.palette[1] = Target::Pc.color([255, 0, 0]);
    program.assets.tiles = vec![0; 32];
    program.assets.tiles.extend([0x11; 32]);
    // Room for the canvas's two sets of four.
    program.assets.tiles.resize(10 * 32, 0);
    program.assets.canvas = Canvas {
        width: 2,
        height: 2,
        first: 2,
        palette: 0,
    };
    let piece = Piece {
        dx: 0,
        dy: 0,
        w: 1,
        h: 1,
        tile: 1,
    };
    program.assets.sprites = vec![SpriteImage {
        width: 8,
        height: 8,
        palette: 0,
        frames: vec![vec![piece]],
    }];
    program
}

fn sound(machine: &mut PcMachine) -> usize {
    let mut audio = Vec::new();
    machine.take_audio(&mut audio);
    audio.len()
}

#[test]
fn an_unseen_frame_runs_the_program_and_nothing_else() {
    let mut seen = machine(&counting());
    let mut unseen = machine(&counting());
    // The canvas is sent after the first frame, which nobody sees here.
    step(&mut seen);
    unseen.step_unseen([Pad::default(); 2]).expect("it runs");
    step(&mut seen);
    step(&mut unseen);
    assert_eq!(unseen.picture(), seen.picture(), "the canvas got lost");
    let red = [255, 0, 0, 255];
    let count = |picture: &[u8]| picture.chunks(4).filter(|p| *p == red).count();
    // The square and one sprite.
    assert_eq!(count(seen.picture()), 16 * 16 + 8 * 8);
    seen.take_log();
    unseen.take_log();
    let first = unseen.picture().to_vec();
    sound(&mut unseen);

    for _ in 0..3 {
        step(&mut seen);
        unseen.step_unseen([Pad::default(); 2]).expect("it runs");
    }
    assert_eq!(unseen.picture(), first, "it drew");
    assert_eq!(sound(&mut unseen), 0, "it made sound");
    assert_eq!(unseen.take_log(), seen.take_log()[..]);

    // The next frame that is seen shows what one would have shown all along.
    step(&mut seen);
    step(&mut unseen);
    assert_ne!(unseen.picture(), first);
    assert_eq!(unseen.picture(), seen.picture());
    assert_eq!(sound(&mut unseen), 800);
}
