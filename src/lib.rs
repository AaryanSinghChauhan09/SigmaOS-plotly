#![forbid(unsafe_code)]
//! SigmaOS Plotly integration: interactive chart and dashboard management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlotlyError {
    #[error("chart not found: {0}")]
    ChartNotFound(String),
    #[error("invalid trace: {0}")]
    InvalidTrace(String),
    #[error("max traces exceeded: {0}")]
    MaxTracesExceeded(usize),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TraceType {
    Scatter,
    Bar,
    Pie,
    Heatmap,
    Histogram,
    Box,
    Violin,
    Funnel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotlyTrace {
    pub name: String,
    pub trace_type: TraceType,
    pub mode: Option<String>,
}
impl PlotlyTrace {
    pub fn new(name: &str, trace_type: TraceType) -> Result<Self, PlotlyError> {
        if name.is_empty() {
            return Err(PlotlyError::InvalidTrace(
                "trace name cannot be empty".into(),
            ));
        }
        Ok(Self {
            name: name.into(),
            trace_type,
            mode: None,
        })
    }
    pub fn with_mode(mut self, mode: &str) -> Self {
        self.mode = Some(mode.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotlyChart {
    pub id: String,
    pub title: String,
    pub traces: Vec<PlotlyTrace>,
    pub max_traces: usize,
    pub template: String,
}
impl PlotlyChart {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            traces: vec![],
            max_traces: 20,
            template: "plotly_dark".into(),
        }
    }
    pub fn add_trace(&mut self, t: PlotlyTrace) -> Result<(), PlotlyError> {
        if self.traces.len() >= self.max_traces {
            return Err(PlotlyError::MaxTracesExceeded(self.max_traces));
        }
        self.traces.push(t);
        Ok(())
    }
    pub fn with_template(mut self, tmpl: &str) -> Self {
        self.template = tmpl.into();
        self
    }
}

pub struct PlotlyManager {
    charts: Vec<PlotlyChart>,
}
impl PlotlyManager {
    pub fn new() -> Self {
        Self { charts: vec![] }
    }
    pub fn add_chart(&mut self, c: PlotlyChart) {
        self.charts.push(c);
    }
    pub fn get_chart(&self, id: &str) -> Result<&PlotlyChart, PlotlyError> {
        self.charts
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(|| PlotlyError::ChartNotFound(id.into()))
    }
}
impl Default for PlotlyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_traces_aaa() {
        // Arrange
        let mut mgr = PlotlyManager::new();
        let mut chart = PlotlyChart::new("c1", "Multi-trace").with_template("ggplot2");
        let t1 = PlotlyTrace::new("Series A", TraceType::Scatter)
            .unwrap()
            .with_mode("lines");
        let t2 = PlotlyTrace::new("Series B", TraceType::Bar).unwrap();
        // Act
        chart.add_trace(t1).unwrap();
        chart.add_trace(t2).unwrap();
        mgr.add_chart(chart);
        // Assert
        assert_eq!(mgr.get_chart("c1").unwrap().traces.len(), 2);
        assert_eq!(mgr.get_chart("c1").unwrap().template, "ggplot2");
    }
    #[test]
    fn test_trace_mode_aaa() {
        // Arrange
        let t = PlotlyTrace::new("Trend", TraceType::Scatter)
            .unwrap()
            .with_mode("lines+markers");
        // Act + Assert
        assert_eq!(t.mode.as_deref(), Some("lines+markers"));
    }
    #[test]
    fn test_invalid_trace_name_aaa() {
        // Arrange / Act
        let result = PlotlyTrace::new("", TraceType::Pie);
        // Assert
        assert!(matches!(result, Err(PlotlyError::InvalidTrace(_))));
    }
    #[test]
    fn test_max_traces_aaa() {
        // Arrange
        let mut chart = PlotlyChart::new("c2", "Full Chart");
        chart.max_traces = 2;
        chart
            .add_trace(PlotlyTrace::new("T1", TraceType::Bar).unwrap())
            .unwrap();
        chart
            .add_trace(PlotlyTrace::new("T2", TraceType::Bar).unwrap())
            .unwrap();
        // Act
        let result = chart.add_trace(PlotlyTrace::new("T3", TraceType::Bar).unwrap());
        // Assert
        assert!(matches!(result, Err(PlotlyError::MaxTracesExceeded(2))));
    }

    #[test]
    fn test_chart_default_values_aaa() {
        // Arrange / Act
        let c = PlotlyChart::new("c1", "Chart");
        // Assert
        assert_eq!(c.max_traces, 20);
        assert_eq!(c.template, "plotly_dark");
        assert!(c.traces.is_empty());
    }

    #[test]
    fn test_with_template_override_aaa() {
        // Arrange / Act
        let c = PlotlyChart::new("c2", "T").with_template("plotly");
        // Assert
        assert_eq!(c.template, "plotly");
    }

    #[test]
    fn test_add_multiple_traces_aaa() {
        // Arrange
        let mut c = PlotlyChart::new("c3", "T");
        // Act
        c.add_trace(PlotlyTrace::new("a", TraceType::Scatter).unwrap())
            .unwrap();
        c.add_trace(PlotlyTrace::new("b", TraceType::Pie).unwrap())
            .unwrap();
        // Assert
        assert_eq!(c.traces.len(), 2);
    }

    #[test]
    fn test_trace_mode_none_by_default_aaa() {
        // Arrange / Act
        let t = PlotlyTrace::new("t", TraceType::Bar).unwrap();
        // Assert
        assert!(t.mode.is_none());
        assert_eq!(t.trace_type, TraceType::Bar);
    }
}
