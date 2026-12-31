//! Riwayat proyek terpadu untuk operasi stroke dan layer.

use crate::drawing::StrokeCommand;
use crate::raster::{LayerCommand, LayerId, LayerStack, LayerStackError, RasterImageError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectCommand {
    Stroke {
        layer_id: LayerId,
        command: StrokeCommand,
    },
    Layer(LayerCommand),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectHistoryError {
    Layer(LayerStackError),
    Image(RasterImageError),
}

impl From<LayerStackError> for ProjectHistoryError {
    fn from(error: LayerStackError) -> Self {
        Self::Layer(error)
    }
}

impl From<RasterImageError> for ProjectHistoryError {
    fn from(error: RasterImageError) -> Self {
        Self::Image(error)
    }
}

impl ProjectCommand {
    fn undo(&self, stack: &mut LayerStack) -> Result<(), ProjectHistoryError> {
        match self {
            Self::Stroke { layer_id, command } => {
                let layer = stack
                    .layer_mut(*layer_id)
                    .ok_or(ProjectHistoryError::Layer(LayerStackError::InvalidIndex))?;
                command.undo(layer.image_mut())?;
            }
            Self::Layer(command) => command.undo(stack)?,
        }
        Ok(())
    }

    fn redo(&self, stack: &mut LayerStack) -> Result<(), ProjectHistoryError> {
        match self {
            Self::Stroke { layer_id, command } => {
                let layer = stack
                    .layer_mut(*layer_id)
                    .ok_or(ProjectHistoryError::Layer(LayerStackError::InvalidIndex))?;
                command.redo(layer.image_mut())?;
            }
            Self::Layer(command) => command.redo(stack)?,
        }
        Ok(())
    }

    fn is_empty(&self) -> bool {
        matches!(self, Self::Stroke { command, .. } if command.is_empty())
    }
}

/// Satu urutan undo/redo untuk stroke dan perubahan layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHistory {
    commands: Vec<ProjectCommand>,
    cursor: usize,
    capacity: usize,
}

impl ProjectHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            commands: Vec::new(),
            cursor: 0,
            capacity,
        }
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }
    pub fn can_redo(&self) -> bool {
        self.cursor < self.commands.len()
    }

    /// Catat operasi yang sudah diterapkan; operasi kosong tidak disimpan.
    pub fn push(&mut self, command: ProjectCommand) {
        if command.is_empty() || self.capacity == 0 {
            return;
        }
        self.commands.truncate(self.cursor);
        self.commands.push(command);
        self.cursor = self.commands.len();
        if self.commands.len() > self.capacity {
            let excess = self.commands.len() - self.capacity;
            self.commands.drain(0..excess);
            self.cursor = self.cursor.saturating_sub(excess);
        }
    }

    pub fn undo(&mut self, stack: &mut LayerStack) -> Result<bool, ProjectHistoryError> {
        if !self.can_undo() {
            return Ok(false);
        }
        let index = self.cursor - 1;
        self.commands[index].undo(stack)?;
        self.cursor = index;
        Ok(true)
    }

    pub fn redo(&mut self, stack: &mut LayerStack) -> Result<bool, ProjectHistoryError> {
        if !self.can_redo() {
            return Ok(false);
        }
        self.commands[self.cursor].redo(stack)?;
        self.cursor += 1;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::{draw_stroke, Brush};
    use crate::raster::{LayerCommand, LayerStack, Rgba8};

    #[test]
    fn undo_redo_mengurutkan_stroke_dan_layer_bersama() {
        let mut stack = LayerStack::new(4, 4).expect("stack valid");
        let mut history = ProjectHistory::new(16);
        let add = LayerCommand::add(&mut stack, "Ink").expect("add valid");
        let id = stack.layers()[0].id();
        history.push(ProjectCommand::Layer(add));

        let brush = Brush::new(1, Rgba8::rgba(255, 0, 0, 255)).expect("brush valid");
        let stroke = draw_stroke(
            stack.layer_mut(id).expect("layer exists").image_mut(),
            brush,
            [1.0, 1.0],
            [1.0, 1.0],
        )
        .expect("stroke valid");
        history.push(ProjectCommand::Stroke {
            layer_id: id,
            command: stroke,
        });
        let rename = LayerCommand::rename(&mut stack, id, "Line Art").expect("rename valid");
        history.push(ProjectCommand::Layer(rename));

        history.undo(&mut stack).expect("undo rename");
        history.undo(&mut stack).expect("undo stroke");
        assert_eq!(
            stack.layer(id).expect("layer exists").image().pixel(1, 1),
            Ok(Rgba8::TRANSPARENT)
        );
        history.undo(&mut stack).expect("undo add");
        assert!(stack.layer(id).is_none());

        history.redo(&mut stack).expect("redo add");
        history.redo(&mut stack).expect("redo stroke");
        history.redo(&mut stack).expect("redo rename");
        assert_eq!(stack.layer(id).expect("layer exists").name(), "Line Art");
        assert_eq!(
            stack.layer(id).expect("layer exists").image().pixel(1, 1),
            Ok(Rgba8::rgba(255, 0, 0, 255))
        );
    }

    #[test]
    fn operasi_baru_membuang_cabang_redo_global() {
        let mut stack = LayerStack::new(2, 2).expect("stack valid");
        let mut history = ProjectHistory::new(8);
        let add = LayerCommand::add(&mut stack, "A").expect("add valid");
        history.push(ProjectCommand::Layer(add));
        history.undo(&mut stack).expect("undo add");
        let add_b = LayerCommand::add(&mut stack, "B").expect("add valid");
        history.push(ProjectCommand::Layer(add_b));
        assert!(!history.can_redo());
        assert_eq!(stack.layers()[0].name(), "B");
    }
}
