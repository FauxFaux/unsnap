use std::io::Write;
use std::time::Duration;

use anyhow::Result;
use anyhow::bail;
use subprocess::Exec;
use subprocess::Redirection;
use tempfile::NamedTempFile;

use crate::titles::cleanup_newlines;

pub fn qalc(input: &str) -> Result<String> {
    let mut temp = NamedTempFile::new()?;

    let input = input.replace(" ;; ", "\n");

    writeln!(&mut temp, "{}", input)?;
    let path = temp.into_temp_path();

    let mut child = Exec::cmd("qalc")
        .arg("-f")
        .arg(path.as_os_str())
        .stdout(Redirection::Pipe)
        .stderr(Redirection::Merge)
        .start()?;

    if let Some(_exit) = child.wait_timeout(Duration::from_secs(1))? {
        let (output, _) = child.communicate()?.read()?;
        Ok(cleanup_newlines(&String::from_utf8_lossy(&output)))
    } else {
        child.kill()?;
        bail!("timeout, kill attempted");
    }
}
