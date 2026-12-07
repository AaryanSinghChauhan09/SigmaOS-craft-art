#![forbid(unsafe_code)]
//! Craft digital painting brush, stroke, and palette engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ArtError {
    #[error("brush size must be >= 1")]
    InvalidBrushSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Brush {
    pub size: u16,
    pub opacity: u8,
}

impl Brush {
    pub fn new(size: u16, opacity: u8) -> Result<Self, ArtError> {
        if size == 0 {
            return Err(ArtError::InvalidBrushSize);
        }
        Ok(Self {
            size,
            opacity: opacity.min(100),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stroke {
    pub brush: Brush,
    pub color: String,
    pub points: Vec<(i32, i32)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Canvas {
    pub strokes: Vec<Stroke>,
}

impl Canvas {
    pub fn push_stroke(&mut self, stroke: Stroke) {
        self.strokes.push(stroke);
    }

    pub fn undo(&mut self) -> Option<Stroke> {
        self.strokes.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_art_canvas_stroke_and_undo_aaa() {
        // Arrange
        let brush = Brush::new(8, 120).unwrap();
        let mut canvas = Canvas::default();

        // Act
        canvas.push_stroke(Stroke {
            brush,
            color: "#2563eb".into(),
            points: vec![(0, 0), (10, 10)],
        });
        let undone = canvas.undo();

        // Assert
        assert_eq!(brush.opacity, 100);
        assert!(undone.is_some());
        assert!(canvas.strokes.is_empty());
    }

    #[test]
    fn test_zero_brush_size_fails_fast_aaa() {
        // Arrange & Act
        let res = Brush::new(0, 50);

        // Assert
        assert_eq!(res, Err(ArtError::InvalidBrushSize));
    }
}
