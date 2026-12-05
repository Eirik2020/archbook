//! Reads `SUMMARY.md` and rebuilds the entries of the mirrored chapters in it,
//! leaving every other line as it was.

use std::collections::BTreeSet;

/// The lines of a `SUMMARY.md`.
#[derive(Debug, Clone)]
pub struct Summary {
    /// The lines, without line endings.
    lines: Vec<String>,
}

/// One entry of the mirrored tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mirrored {
    /// The chapter's link, such as `architecture/link/frame.md`.
    pub link: String,
    /// The title shown in the sidebar.
    pub title: String,
    /// How many mirrored chapters it is nested in.
    pub depth: usize,
}

/// The indentation width and the link of a list entry such as
/// `  - [Frame](architecture/link/frame.md)`, or `None` for any other line.
fn entry(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    let indent = line[..line.len() - trimmed.len()]
        .chars()
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum();
    let rest = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))?;
    let start = rest.find("](")? + 2;
    let end = start + rest[start..].find(')')?;
    Some((indent, &rest[start..end]))
}

/// The index just past the entry at `at` in `lines`, whose indentation is
/// `indent`, and all entries nested below it.
fn end_of_block(lines: &[String], at: usize, indent: usize) -> usize {
    let mut end = at + 1;
    while lines
        .get(end)
        .and_then(|l| entry(l))
        .is_some_and(|(i, _)| i > indent)
    {
        end += 1;
    }
    end
}

impl Summary {
    /// Reads the text of a `SUMMARY.md`.
    pub fn parse(text: &str) -> Self {
        Self {
            lines: text.lines().map(str::to_owned).collect(),
        }
    }

    /// The text, ending in a newline.
    pub fn render(&self) -> String {
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }

    /// Whether any line links to `link`, as a list entry or a prefix or suffix chapter.
    pub fn has(&self, link: &str) -> bool {
        let needle = format!("]({link})");
        self.lines.iter().any(|line| line.contains(&needle))
    }

    /// The links of the list entries, in order.
    pub fn links(&self) -> Vec<String> {
        (self.lines.iter())
            .filter_map(|l| entry(l))
            .map(|(_, link)| link.to_owned())
            .collect()
    }

    /// Replaces the entries whose links are `managed` with `mirrored`, nested
    /// by depth ([ADR 4](https://eirik2020.github.io/archbook/adr/0004-rebuild-the-mirrored-entries-of-summary-md-on-every-run.html)).
    ///
    /// The tree goes where the first managed entry was, indented as the
    /// shallowest one was. If there was none, it goes after the last top-level
    /// entry linking into `part_dir/`, or in a new part at the end of the file.
    /// An entry that is not managed but is nested under a managed one moves
    /// with it; every other line stays as it was.
    pub fn mirror(
        &mut self,
        managed: &dyn Fn(&str) -> bool,
        mirrored: &[Mirrored],
        part_dir: &str,
    ) {
        let unit = self.indent_unit();
        let mut kept: Vec<String> = Vec::new();
        // Where the first managed entry was in `kept`, and the least indentation of one.
        let mut at: Option<usize> = None;
        let mut base: Option<usize> = None;
        // Lines nested under a managed entry: its link, their indentation
        // relative to it, and their text.
        let mut attached: Vec<(String, usize, String)> = Vec::new();
        // The entries still open at the current line: each one's indentation,
        // and the managed entry it is or is nested in, with that one's indentation.
        let mut open: Vec<(usize, Option<(String, usize)>)> = Vec::new();

        for line in &self.lines {
            let Some((indent, link)) = entry(line) else {
                open.clear();
                kept.push(line.clone());
                continue;
            };
            while open.last().is_some_and(|(i, _)| *i >= indent) {
                open.pop();
            }
            let owner = open.last().and_then(|(_, owner)| owner.clone());
            if managed(link) {
                at.get_or_insert(kept.len());
                base = Some(base.map_or(indent, |b| b.min(indent)));
                open.push((indent, Some((link.to_owned(), indent))));
            } else if let Some((owner, owner_indent)) = owner {
                let text = line.trim_start().to_owned();
                attached.push((owner.clone(), indent - owner_indent, text));
                open.push((indent, Some((owner, owner_indent))));
            } else {
                open.push((indent, None));
                kept.push(line.clone());
            }
        }

        let (at, base) = match (at, base) {
            (Some(at), Some(base)) => (at, base),
            _ if mirrored.is_empty() => {
                self.lines = kept;
                return;
            }
            _ => Self::new_place(&mut kept, part_dir),
        };

        let mut tree = Vec::new();
        let mut placed = BTreeSet::new();
        for chapter in mirrored {
            let indent = base + chapter.depth * unit;
            tree.push(format!(
                "{}- [{}]({})",
                " ".repeat(indent),
                chapter.title,
                chapter.link
            ));
            for (_, relative, text) in attached.iter().filter(|(o, ..)| *o == chapter.link) {
                tree.push(format!("{}{text}", " ".repeat(indent + relative)));
            }
            placed.insert(chapter.link.as_str());
        }
        // Lines that were nested under an entry that is gone stay, one level up.
        for (_, relative, text) in attached
            .iter()
            .filter(|(o, ..)| !placed.contains(o.as_str()))
        {
            let indent = base + relative.saturating_sub(unit);
            tree.push(format!("{}{text}", " ".repeat(indent)));
        }
        kept.splice(at..at, tree);
        self.lines = kept;
    }

    /// Where a tree goes when no managed entry exists yet, and its
    /// indentation: after the last top-level entry linking into `part_dir/`,
    /// or in a new part added to the end of `lines`.
    fn new_place(lines: &mut Vec<String>, part_dir: &str) -> (usize, usize) {
        let prefix = format!("{part_dir}/");
        let top: Vec<(usize, usize)> = (lines.iter().enumerate())
            .filter_map(|(at, l)| {
                entry(l)
                    .filter(|(_, k)| k.starts_with(&prefix))
                    .map(|(i, _)| (at, i))
            })
            .collect();
        if let Some(base) = top.iter().map(|&(_, i)| i).min() {
            let last = (top.iter().rev())
                .find(|&&(_, i)| i == base)
                .map_or(0, |&(at, _)| at);
            return (end_of_block(lines, last, base), base);
        }
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        let name = part_dir.rsplit('/').next().unwrap_or(part_dir);
        let mut chars = name.chars();
        let part: String = (chars.next())
            .map(|c| c.to_uppercase().chain(chars).collect())
            .unwrap_or_default();
        lines.extend([String::new(), format!("# {part}"), String::new()]);
        (lines.len(), 0)
    }

    /// The smallest indentation of a nested entry, or 2 if none is nested.
    fn indent_unit(&self) -> usize {
        (self.lines.iter())
            .filter_map(|l| entry(l))
            .map(|(i, _)| i)
            .filter(|&i| i > 0)
            .min()
            .unwrap_or(2)
    }
}

#[cfg(test)]
mod tests {
    use super::{Mirrored, Summary, entry};

    /// A mirrored entry for `path` below `arch/`, at `depth`.
    fn chapter(path: &str, title: &str, depth: usize) -> Mirrored {
        Mirrored {
            link: format!("arch/{path}.md"),
            title: title.to_owned(),
            depth,
        }
    }

    /// Whether `link` is a module chapter in these tests.
    fn managed(link: &str) -> bool {
        link.starts_with("arch/") && link != "arch/overview.md"
    }

    #[test]
    fn reads_entries_and_ignores_other_lines() {
        assert_eq!(entry("  - [Frame](a/frame.md)"), Some((2, "a/frame.md")));
        assert_eq!(entry("\t* [X](x.md)"), Some((4, "x.md")));
        assert_eq!(entry("[Introduction](intro.md)"), None);
        assert_eq!(entry("# Architecture"), None);
    }

    #[test]
    fn a_new_parent_takes_its_children_under_it() {
        let mut summary = Summary::parse(
            "# Summary\n\n- [A](arch/a.md)\n  - [D](arch/a/c/d.md)\n    - [E](arch/a/c/d/e.md)\n",
        );
        let tree = [
            chapter("a", "A", 0),
            chapter("a/c", "C", 1),
            chapter("a/c/d", "D", 2),
            chapter("a/c/d/e", "E", 3),
        ];
        summary.mirror(&managed, &tree, "arch");
        assert_eq!(
            summary.render(),
            "# Summary\n\n- [A](arch/a.md)\n  - [C](arch/a/c.md)\n    - [D](arch/a/c/d.md)\n      - [E](arch/a/c/d/e.md)\n"
        );
    }

    #[test]
    fn other_entries_stay_and_entries_under_a_chapter_move_with_it() {
        let mut summary = Summary::parse(
            "# Summary\n\n- [Overview](arch/overview.md)\n- [B](arch/b.md)\n    - [B timing](b-timing.md)\n- [A](arch/a.md)\n\n# Appendix\n\n- [Glossary](glossary.md)\n",
        );
        let tree = [chapter("a", "A", 0), chapter("b", "B", 0)];
        summary.mirror(&managed, &tree, "arch");
        assert_eq!(
            summary.render(),
            "# Summary\n\n- [Overview](arch/overview.md)\n- [A](arch/a.md)\n- [B](arch/b.md)\n    - [B timing](b-timing.md)\n\n# Appendix\n\n- [Glossary](glossary.md)\n"
        );
    }

    #[test]
    fn the_tree_follows_other_entries_or_starts_a_part() {
        let mut summary =
            Summary::parse("# Summary\n\n- [Overview](arch/overview.md)\n- [Z](z.md)\n");
        summary.mirror(&managed, &[chapter("a", "A", 0)], "arch");
        assert_eq!(
            summary.render(),
            "# Summary\n\n- [Overview](arch/overview.md)\n- [A](arch/a.md)\n- [Z](z.md)\n"
        );

        let mut summary = Summary::parse("# Summary\n\n[Intro](intro.md)\n\n");
        summary.mirror(&managed, &[chapter("a", "A", 0)], "arch");
        assert_eq!(
            summary.render(),
            "# Summary\n\n[Intro](intro.md)\n\n# Arch\n\n- [A](arch/a.md)\n"
        );
    }

    #[test]
    fn mirroring_twice_changes_nothing_more() {
        let text =
            "# Summary\n\n- [A](arch/a.md)\n    - [B](arch/a/b.md)\n        - [Notes](notes.md)\n";
        let tree = [chapter("a", "A", 0), chapter("a/b", "B", 1)];
        let mut summary = Summary::parse(text);
        summary.mirror(&managed, &tree, "arch");
        assert_eq!(summary.render(), text);
    }
}
