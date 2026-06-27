
#[cfg(target_os="linux")]
pub mod linux;

#[derive(Debug,Clone,Eq,PartialEq,Copy)]

pub enum DeviceClass {
    LinuxEdge,
    Android,
    WindowsTerminal,
    Unknown
}

pub fn detect_device_class()-> DeviceClass {
#[cfg (target_os="linux")]
{
    DeviceClass::LinuxEdge
}
#[cfg (target_os="android")]
{
    DeviceClass::Android
}
#[cfg (target_os="windows")]
{
    DeviceClass::WindowsTerminal
}
#[cfg (not(any(target_os="linux",target_os="android",target_os="windows")))]
{
    DeviceClass::Unknown
}
}

#[test]
fn detect_a_known_class_on_this_build() {
    let class = detect_device_class();

    println!("Detected class: {:?}", class);

    assert_ne!(
        class,
        DeviceClass::Unknown,
        "device class detection failed on this platform"
    );
}
