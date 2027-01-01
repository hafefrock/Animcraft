//! Validated command model for Animcraft's JavaScript Canvas 2D-compatible API.
//!
//! This module intentionally defines a safe, serializable-style command boundary.
//! It does not embed a browser, execute JavaScript, or render pixels itself.

/// Maximum number of commands accepted in one plugin drawing batch.
pub const MAX_CANVAS_COMMANDS_PER_BATCH: usize = 65_536;

/// Canvas-compatible path and drawing operations supported by the initial host API.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Canvas2DCommand {
    Save,
    Restore,
    BeginPath,
    ClosePath,
    MoveTo {
        x: f32,
        y: f32,
    },
    LineTo {
        x: f32,
        y: f32,
    },
    QuadraticCurveTo {
        cpx: f32,
        cpy: f32,
        x: f32,
        y: f32,
    },
    BezierCurveTo {
        cp1x: f32,
        cp1y: f32,
        cp2x: f32,
        cp2y: f32,
        x: f32,
        y: f32,
    },
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    Arc {
        x: f32,
        y: f32,
        radius: f32,
        start_radians: f32,
        end_radians: f32,
        anticlockwise: bool,
    },
    SetLineWidth(f32),
    SetGlobalAlpha(f32),
    Fill,
    Stroke,
    ClearRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    FillRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    StrokeRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

/// Validation failures for an untrusted plugin command batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canvas2DError {
    EmptyBatch,
    TooManyCommands,
    NonFiniteNumber,
    NegativeOrZeroLineWidth,
    InvalidAlpha,
    NegativeRadius,
    NegativeRectangleSize,
    UnbalancedSaveRestore,
}

/// A bounded and validated batch of Canvas-compatible operations.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas2DBatch {
    commands: Vec<Canvas2DCommand>,
}

impl Canvas2DBatch {
    /// Validates an untrusted command list before it reaches the document/renderer.
    pub fn new(commands: Vec<Canvas2DCommand>) -> Result<Self, Canvas2DError> {
        if commands.is_empty() {
            return Err(Canvas2DError::EmptyBatch);
        }
        if commands.len() > MAX_CANVAS_COMMANDS_PER_BATCH {
            return Err(Canvas2DError::TooManyCommands);
        }

        let mut save_depth = 0usize;
        for command in &commands {
            match *command {
                Canvas2DCommand::Save => {
                    save_depth = save_depth
                        .checked_add(1)
                        .ok_or(Canvas2DError::UnbalancedSaveRestore)?;
                }
                Canvas2DCommand::Restore => {
                    if save_depth == 0 {
                        return Err(Canvas2DError::UnbalancedSaveRestore);
                    }
                    save_depth -= 1;
                }
                Canvas2DCommand::MoveTo { x, y } | Canvas2DCommand::LineTo { x, y } => {
                    finite(&[x, y])?
                }
                Canvas2DCommand::QuadraticCurveTo { cpx, cpy, x, y } => {
                    finite(&[cpx, cpy, x, y])?
                }
                Canvas2DCommand::BezierCurveTo {
                    cp1x,
                    cp1y,
                    cp2x,
                    cp2y,
                    x,
                    y,
                } => finite(&[cp1x, cp1y, cp2x, cp2y, x, y])?,
                Canvas2DCommand::Rect {
                    x,
                    y,
                    width,
                    height,
                }
                | Canvas2DCommand::ClearRect {
                    x,
                    y,
                    width,
                    height,
                }
                | Canvas2DCommand::FillRect {
                    x,
                    y,
                    width,
                    height,
                }
                | Canvas2DCommand::StrokeRect {
                    x,
                    y,
                    width,
                    height,
                } => {
                    finite(&[x, y, width, height])?;
                    if width < 0.0 || height < 0.0 {
                        return Err(Canvas2DError::NegativeRectangleSize);
                    }
                }
                Canvas2DCommand::Arc {
                    x,
                    y,
                    radius,
                    start_radians,
                    end_radians,
                    ..
                } => {
                    finite(&[x, y, radius, start_radians, end_radians])?;
                    if radius < 0.0 {
                        return Err(Canvas2DError::NegativeRadius);
                    }
                }
                Canvas2DCommand::SetLineWidth(width) => {
                    finite(&[width])?;
                    if width <= 0.0 {
                        return Err(Canvas2DError::NegativeOrZeroLineWidth);
                    }
                }
                Canvas2DCommand::SetGlobalAlpha(alpha) => {
                    finite(&[alpha])?;
                    if !(0.0..=1.0).contains(&alpha) {
                        return Err(Canvas2DError::InvalidAlpha);
                    }
                }
                Canvas2DCommand::BeginPath
                | Canvas2DCommand::ClosePath
                | Canvas2DCommand::Fill
                | Canvas2DCommand::Stroke => {}
            }
        }
        if save_depth != 0 {
            return Err(Canvas2DError::UnbalancedSaveRestore);
        }
        Ok(Self { commands })
    }

    pub fn commands(&self) -> &[Canvas2DCommand] {
        &self.commands
    }

    pub fn into_commands(self) -> Vec<Canvas2DCommand> {
        self.commands
    }
}

fn finite(values: &[f32]) -> Result<(), Canvas2DError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(Canvas2DError::NonFiniteNumber)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menerima_batch_canvas_valid() {
        let batch = Canvas2DBatch::new(vec![
            Canvas2DCommand::Save,
            Canvas2DCommand::BeginPath,
            Canvas2DCommand::MoveTo { x: 1.0, y: 2.0 },
            Canvas2DCommand::LineTo { x: 5.0, y: 8.0 },
            Canvas2DCommand::SetLineWidth(2.0),
            Canvas2DCommand::Stroke,
            Canvas2DCommand::Restore,
        ])
        .expect("batch valid");
        assert_eq!(batch.commands().len(), 7);
    }

    #[test]
    fn menolak_angka_non_finite() {
        assert_eq!(
            Canvas2DBatch::new(vec![Canvas2DCommand::MoveTo {
                x: f32::NAN,
                y: 0.0,
            }]),
            Err(Canvas2DError::NonFiniteNumber)
        );
    }

    #[test]
    fn menolak_alpha_di_luar_rentang() {
        assert_eq!(
            Canvas2DBatch::new(vec![Canvas2DCommand::SetGlobalAlpha(1.1)]),
            Err(Canvas2DError::InvalidAlpha)
        );
    }

    #[test]
    fn menolak_restore_tanpa_save() {
        assert_eq!(
            Canvas2DBatch::new(vec![Canvas2DCommand::Restore]),
            Err(Canvas2DError::UnbalancedSaveRestore)
        );
    }

    #[test]
    fn menolak_save_yang_tidak_dipasangkan() {
        assert_eq!(
            Canvas2DBatch::new(vec![Canvas2DCommand::Save, Canvas2DCommand::BeginPath]),
            Err(Canvas2DError::UnbalancedSaveRestore)
        );
    }

    #[test]
    fn menolak_radius_negatif() {
        assert_eq!(
            Canvas2DBatch::new(vec![Canvas2DCommand::Arc {
                x: 0.0,
                y: 0.0,
                radius: -1.0,
                start_radians: 0.0,
                end_radians: 1.0,
                anticlockwise: false,
            }]),
            Err(Canvas2DError::NegativeRadius)
        );
    }

    #[test]
    fn menolak_batch_kosong() {
        assert_eq!(
            Canvas2DBatch::new(Vec::new()),
            Err(Canvas2DError::EmptyBatch)
        );
    }
}
