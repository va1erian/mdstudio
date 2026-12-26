//! The `sample` part of an instrument: a WAV file of the project.

use rivet_mir::instruments::Sample;
use rivet_sample::Wave;
use rivet_syntax::ast::{Expr, ExprKind, Group};

use crate::Files;
use crate::context::{Checked, Context};
use crate::instruments::{no_blocks, own_note, unknown};
use crate::settings::SAMPLE;

/// The note of a recording whose file does not say which it is: C4.
const ROOT: u16 = 60 * 16;

/// Checks a `sample` part and reads its file.
pub fn sample<'a>(cx: &mut Context<'a>, group: &'a Group, files: &dyn Files) -> Checked<Sample> {
    no_blocks(cx, group)?;
    let [release] = &SAMPLE;
    let (mut wave, mut root, mut fall) = (None, None, release.default);
    for setting in &group.settings {
        match setting.key.text.as_str() {
            "file" => wave = Some(read(cx, files, &setting.value)?),
            "root" => root = Some(u16::from(own_note(cx, &setting.value)?) * 16),
            name if name == release.name => fall = cx.number(&setting.value, release)?,
            _ => return unknown(cx, setting, "`file`, `root` and `release`"),
        }
    }
    let Some(wave) = wave else {
        let help = "such as `file: \"samples/drum.wav\"`";
        return cx.error_help(group.name.span, "`sample` needs a `file`", help);
    };
    Ok(Sample {
        samples: wave.samples.into(),
        rate: wave.rate,
        root: root.or(wave.root).unwrap_or(ROOT),
        repeat: wave.repeat.map(|from| from as u32),
        release: fall as u8,
    })
}

fn read(cx: &mut Context<'_>, files: &dyn Files, value: &Expr) -> Checked<Wave> {
    let ExprKind::Str(path) = &value.kind else {
        return cx.error(value.span, "this is the name of a WAV file, as a string");
    };
    let wave = files
        .read(path)
        .and_then(|bytes| Wave::parse(&bytes).map_err(|problem| problem.to_string()));
    wave.or_else(|reason| cx.error(value.span, format!("cannot read `{path}`: {reason}")))
}
