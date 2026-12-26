use crate::*;

/// SDL struct `hid_device`.
#[repr(C)]
pub struct hid_device {
    _private: [u8; 0],
}

/// SDL enum `hid_bus_type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum hid_bus_type {
    /// Unknown bus type
    UNKNOWN = 0,
    /// USB bus Specifications: <https://usb.org/hid>
    USB = 1,
    /// Bluetooth or Bluetooth LE bus Specifications: <https://www.bluetooth.com/specifications/specs/human-interface-device-profile-1-1-1/> <https://www.bluetooth.com/specifications/specs/hid-service-1-0/> <https://www.bluetooth.com/specifications/specs/hid-over-gatt-profile-1-0/>
    BLUETOOTH = 2,
    /// I2C bus Specifications: <https://docs.microsoft.com/previous-versions/windows/hardware/design/dn642101(v=vs.85)>
    I2C = 3,
    /// SPI bus Specifications: <https://www.microsoft.com/download/details.aspx?id=103325>
    SPI = 4,
}

/// SDL struct `hid_device_info`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct hid_device_info {
    /// Platform-specific device path
    pub path: *mut c_char,
    /// Device Vendor ID
    pub vendor_id: c_ushort,
    /// Device Product ID
    pub product_id: c_ushort,
    /// Serial Number
    pub serial_number: *mut wchar_t,
    /// Device Release Number in binary-coded decimal, also known as Device Version Number
    pub release_number: c_ushort,
    /// Manufacturer String
    pub manufacturer_string: *mut wchar_t,
    /// Product string
    pub product_string: *mut wchar_t,
    /// Usage Page for this Device/Interface (Windows/Mac/hidraw only)
    pub usage_page: c_ushort,
    /// Usage for this Device/Interface (Windows/Mac/hidraw only)
    pub usage: c_ushort,
    /// The USB interface which this logical device represents.
    /// Valid only if the device is a USB HID device. Set to -1 in all other cases.
    pub interface_number: c_int,
    /// Additional information about the USB interface. Valid on libusb and Android implementations.
    pub interface_class: c_int,
    /// Field `interface_subclass`.
    pub interface_subclass: c_int,
    /// Field `interface_protocol`.
    pub interface_protocol: c_int,
    /// Underlying bus type
    pub bus_type: hid_bus_type,
    /// Pointer to the next device
    pub next: *mut hid_device_info,
}

/// SDL constant `PROP_HIDAPI_LIBUSB_DEVICE_HANDLE_POINTER`.
pub const PROP_HIDAPI_LIBUSB_DEVICE_HANDLE_POINTER: &str = "SDL.hidapi.libusb.device.handle";

unsafe extern "C" {
    /// SDL C binding `SDL_hid_init`.
    #[link_name = "SDL_hid_init"]
    pub fn hid_init() -> c_int;
    /// SDL C binding `SDL_hid_exit`.
    #[link_name = "SDL_hid_exit"]
    pub fn hid_exit() -> c_int;
    /// SDL C binding `SDL_hid_device_change_count`.
    #[link_name = "SDL_hid_device_change_count"]
    pub fn hid_device_change_count() -> u32;
    /// SDL C binding `SDL_hid_enumerate`.
    #[link_name = "SDL_hid_enumerate"]
    pub fn hid_enumerate(vendor_id: c_ushort, product_id: c_ushort) -> *mut hid_device_info;
    /// SDL C binding `SDL_hid_free_enumeration`.
    #[link_name = "SDL_hid_free_enumeration"]
    pub fn hid_free_enumeration(devs: *mut hid_device_info);
    /// SDL C binding `SDL_hid_open`.
    #[link_name = "SDL_hid_open"]
    pub fn hid_open(
        vendor_id: c_ushort,
        product_id: c_ushort,
        serial_number: *mut wchar_t,
    ) -> *mut hid_device;
    /// SDL C binding `SDL_hid_open_path`.
    #[link_name = "SDL_hid_open_path"]
    pub fn hid_open_path(path: *const c_char) -> *mut hid_device;
    /// SDL C binding `SDL_hid_get_properties`.
    #[link_name = "SDL_hid_get_properties"]
    pub fn hid_get_properties(dev: *mut hid_device) -> PropertiesID;
    /// SDL C binding `SDL_hid_write`.
    #[link_name = "SDL_hid_write"]
    pub fn hid_write(dev: *mut hid_device, data: *mut u8, length: usize) -> c_int;
    /// SDL C binding `SDL_hid_read_timeout`.
    #[link_name = "SDL_hid_read_timeout"]
    pub fn hid_read_timeout(
        dev: *mut hid_device,
        data: *mut u8,
        length: usize,
        milliseconds: c_int,
    ) -> c_int;
    /// SDL C binding `SDL_hid_read`.
    #[link_name = "SDL_hid_read"]
    pub fn hid_read(dev: *mut hid_device, data: *mut u8, length: usize) -> c_int;
    /// SDL C binding `SDL_hid_set_nonblocking`.
    #[link_name = "SDL_hid_set_nonblocking"]
    pub fn hid_set_nonblocking(dev: *mut hid_device, nonblock: c_int) -> c_int;
    /// SDL C binding `SDL_hid_send_feature_report`.
    #[link_name = "SDL_hid_send_feature_report"]
    pub fn hid_send_feature_report(dev: *mut hid_device, data: *mut u8, length: usize) -> c_int;
    /// SDL C binding `SDL_hid_get_feature_report`.
    #[link_name = "SDL_hid_get_feature_report"]
    pub fn hid_get_feature_report(dev: *mut hid_device, data: *mut u8, length: usize) -> c_int;
    /// SDL C binding `SDL_hid_get_input_report`.
    #[link_name = "SDL_hid_get_input_report"]
    pub fn hid_get_input_report(dev: *mut hid_device, data: *mut u8, length: usize) -> c_int;
    /// SDL C binding `SDL_hid_close`.
    #[link_name = "SDL_hid_close"]
    pub fn hid_close(dev: *mut hid_device) -> c_int;
    /// SDL C binding `SDL_hid_get_manufacturer_string`.
    #[link_name = "SDL_hid_get_manufacturer_string"]
    pub fn hid_get_manufacturer_string(
        dev: *mut hid_device,
        string: *mut wchar_t,
        maxlen: usize,
    ) -> c_int;
    /// SDL C binding `SDL_hid_get_product_string`.
    #[link_name = "SDL_hid_get_product_string"]
    pub fn hid_get_product_string(
        dev: *mut hid_device,
        string: *mut wchar_t,
        maxlen: usize,
    ) -> c_int;
    /// SDL C binding `SDL_hid_get_serial_number_string`.
    #[link_name = "SDL_hid_get_serial_number_string"]
    pub fn hid_get_serial_number_string(
        dev: *mut hid_device,
        string: *mut wchar_t,
        maxlen: usize,
    ) -> c_int;
    /// SDL C binding `SDL_hid_get_indexed_string`.
    #[link_name = "SDL_hid_get_indexed_string"]
    pub fn hid_get_indexed_string(
        dev: *mut hid_device,
        string_index: c_int,
        string: *mut wchar_t,
        maxlen: usize,
    ) -> c_int;
    /// SDL C binding `SDL_hid_get_device_info`.
    #[link_name = "SDL_hid_get_device_info"]
    pub fn hid_get_device_info(dev: *mut hid_device) -> *mut hid_device_info;
    /// SDL C binding `SDL_hid_get_report_descriptor`.
    #[link_name = "SDL_hid_get_report_descriptor"]
    pub fn hid_get_report_descriptor(dev: *mut hid_device, buf: *mut u8, buf_size: usize) -> c_int;
    /// SDL C binding `SDL_hid_ble_scan`.
    #[link_name = "SDL_hid_ble_scan"]
    pub fn hid_ble_scan(active: bool);
}
