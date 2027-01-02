/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/winget.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Readable text from winget's console output (spinner and         */
/*            progress-bar lines removed).                                    */
/*                                                                            */
/* ************************************************************************** */

//! Readable text from winget's console output (spinner and progress-bar lines removed).

/// A line that only draws progress: spinner strokes, bar blocks, percentages and sizes.
fn is_progress(l: &str) -> bool {
    l.contains(['█', '▒', '░', '▏']) || l.chars().all(|c| "-\\|/ .".contains(c))
}

/// Lines a person would read; text rewritten with carriage returns keeps its last state.
pub fn clean(text: &str) -> String {
    let last = |l: &str| l.trim_end().rsplit('\r').next().unwrap_or("").trim().to_string();
    text.split('\n').map(last).filter(|l| !is_progress(l)).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn progress_is_removed() {
        let t = "\r   - \r   \\ \r                \rFound Docker Desktop [Docker.DockerDesktop]\r\n\
                 \r  ██████▒▒▒▒  12.0 MB / 24.0 MB\r\n\r\nSuccessfully installed\r\n";
        assert_eq!(super::clean(t), "Found Docker Desktop [Docker.DockerDesktop]\nSuccessfully installed");
        assert_eq!(super::clean("\r\n - \r\n"), "");
    }
}
