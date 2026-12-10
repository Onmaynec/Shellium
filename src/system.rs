//! Local system snapshot. Windows APIs only; no WMI or external processes.
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct Snapshot {
    pub platform: &'static str,
    pub architecture: &'static str,
    pub available_threads: Option<usize>,
    pub ram_total_bytes: Option<u64>,
    pub ram_available_bytes: Option<u64>,
    pub battery_percent: Option<u8>,
    pub ac_connected: Option<bool>,
    pub elevated: Option<bool>,
    pub cpu_percent: Option<f64>,
}

pub fn snapshot(sample_cpu: bool) -> Snapshot {
    let mut result = Snapshot {
        platform: std::env::consts::OS, architecture: std::env::consts::ARCH,
        available_threads: std::thread::available_parallelism().ok().map(|n|n.get()),
        ..Snapshot::default()
    };
    platform(&mut result,sample_cpu);
    result
}
#[cfg(not(windows))]
fn platform(_: &mut Snapshot, _: bool) {}

#[cfg(windows)]
fn platform(result: &mut Snapshot, sample_cpu: bool) {
    #[repr(C)]
    struct Memory { length:u32, load:u32, total:u64, available:u64, page_total:u64, page_available:u64, virtual_total:u64, virtual_available:u64, extended:u64 }
    #[repr(C)]
    struct Power { ac:u8, flags:u8, percent:u8, system:u8, life:u32, full:u32 }
    #[repr(C)]
    #[derive(Default)]
    struct FileTime { low:u32, high:u32 }
    impl FileTime { fn ticks(&self)->u64 { (u64::from(self.high)<<32)|u64::from(self.low) } }
    #[link(name="kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(memory:*mut Memory)->i32;
        fn GetSystemPowerStatus(power:*mut Power)->i32;
        fn GetSystemTimes(idle:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;
    }
    #[link(name="shell32")]
    extern "system" { fn IsUserAnAdmin()->i32; }
    let mut memory=Memory {length:std::mem::size_of::<Memory>() as u32,load:0,total:0,available:0,page_total:0,page_available:0,virtual_total:0,virtual_available:0,extended:0};
    let mut power=Power {ac:255,flags:255,percent:255,system:0,life:0,full:0};
    // SAFETY: C-compatible writable structures with documented layout.
    unsafe {
        if GlobalMemoryStatusEx(&mut memory)!=0 {result.ram_total_bytes=Some(memory.total);result.ram_available_bytes=Some(memory.available);}
        if GetSystemPowerStatus(&mut power)!=0 {
            if power.flags!=255 && power.flags&128==0 && power.percent<=100 {result.battery_percent=Some(power.percent);}
            if power.ac<=1 {result.ac_connected=Some(power.ac==1);}
        }
        result.elevated=Some(IsUserAnAdmin()!=0);
    }
    if sample_cpu {
        let times=|| {
            let (mut i,mut k,mut u)=(FileTime::default(),FileTime::default(),FileTime::default());
            // SAFETY: three distinct valid FILETIME pointers.
            if unsafe {GetSystemTimes(&mut i,&mut k,&mut u)}==0 {None} else {Some((i.ticks(),k.ticks(),u.ticks()))}
        };
        if let Some(a)=times() {
            std::thread::sleep(std::time::Duration::from_millis(120));
            if let Some(b)=times() {
                let idle=b.0.saturating_sub(a.0);
                let total=b.1.saturating_sub(a.1).saturating_add(b.2.saturating_sub(a.2));
                if total>0 {result.cpu_percent=Some(100.0*(total.saturating_sub(idle)) as f64/total as f64);}
            }
        }
    }
}
