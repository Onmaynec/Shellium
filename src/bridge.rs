//! Fixed cross-shell recipes. No inference, retries, eval or user-supplied shell text.
use serde::Serialize;
#[derive(Debug,Clone,Copy,clap::ValueEnum)]
pub enum Recipe{Date,Location,WindowsVersion,Files}
#[derive(Debug,Serialize)]
pub struct Plan{pub shell:&'static str,pub executable:&'static str,pub args:Vec<&'static str>}
pub fn plan(recipe:Recipe)->Plan{
    match recipe{
        Recipe::Date=>Plan{shell:"powershell",executable:"WindowsPowerShell/v1.0/powershell.exe",args:vec!["-NoProfile","-NonInteractive","-Command","Get-Date"]},
        Recipe::Location=>Plan{shell:"powershell",executable:"WindowsPowerShell/v1.0/powershell.exe",args:vec!["-NoProfile","-NonInteractive","-Command","Get-Location"]},
        Recipe::WindowsVersion=>Plan{shell:"cmd",executable:"cmd.exe",args:vec!["/d","/c","ver"]},
        Recipe::Files=>Plan{shell:"cmd",executable:"cmd.exe",args:vec!["/d","/c","dir /b"]},
    }
}
#[cfg(windows)]
fn system_directory()->Result<std::path::PathBuf,String>{
    use std::os::windows::ffi::OsStringExt;
    #[link(name="kernel32")]
    extern "system"{fn GetSystemDirectoryW(buffer:*mut u16,size:u32)->u32;}
    let mut buffer=vec![0u16;32768];
    // SAFETY: buffer points to allocated writable UTF-16 storage.
    let len=unsafe{GetSystemDirectoryW(buffer.as_mut_ptr(),buffer.len() as u32)} as usize;
    if len==0||len>=buffer.len(){return Err("cannot resolve Windows system directory".into());}
    Ok(std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len])))
}
pub fn run(recipe:Recipe)->Result<(),String>{
    #[cfg(windows)]{
        let p=plan(recipe);
        let exe=system_directory()?.join(p.executable);
        let status=std::process::Command::new(exe).args(p.args).status().map_err(|e|format!("cannot start shell: {}",e.kind()))?;
        if !status.success(){return Err(format!("shell exited with {}",status.code().map_or_else(||"unknown status".into(),|c|c.to_string())));}
        Ok(())
    }
    #[cfg(not(windows))]{
        let _=recipe;
        Err("bridge execution requires Windows; plan is available on all platforms".into())
    }
}
