use super::RenderGraphView;
use crate::RenderAccessMode;
use std::fmt::{self, Display, Formatter};

impl Display for RenderGraphView<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{} | {} passes | {} resources | {} dependencies",
            self.graph.name(),
            self.passes.len(),
            self.rows.len(),
            self.edges.len()
        )?;
        for (i, pass) in self.passes.iter().enumerate() {
            writeln!(f, "P{i}  {:?}  {}", pass.kind(), pass.name())?;
        }
        writeln!(f, "\nDependencies")?;
        for (from, to) in &self.edges {
            writeln!(f, "P{from} -> P{to}")?;
        }
        writeln!(
            f,
            "\nR read | W write | RW read/write | - live | . inactive"
        )?;
        writeln!(f, "A logical allocation | T planned image slot")?;
        let width = self.passes.len().saturating_sub(1).to_string().len() + 2;
        for i in 0..self.passes.len() {
            write!(f, "P{i:<digits$}", digits = width - 1)?;
        }
        writeln!(f, " Resource")?;
        for row in self.rows.values() {
            let resource = row.resource;
            let interval = self.compiled.interval(resource.id());
            let mut accesses = row.accesses.iter().peekable();
            for i in 0..self.passes.len() {
                let symbol = match accesses.next_if(|(pass, _)| *pass == i) {
                    Some((_, RenderAccessMode::Read)) => "R",
                    Some((_, RenderAccessMode::Write)) => "W",
                    Some((_, RenderAccessMode::ReadWrite)) => "RW",
                    None if interval.is_some_and(|t| t.contains(i)) => "-",
                    None => ".",
                };
                write!(f, "{symbol:^width$}")?;
            }
            writeln!(
                f,
                " {}  {:?} {:?}  {}",
                resource.name(),
                resource.kind(),
                resource.lifetime(),
                self.labels(row)
            )?;
        }
        Ok(())
    }
}
