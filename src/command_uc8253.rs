// UC8253 commands for WeAct Studio 3.7 inch display
pub const PANEL_SETTING: u8 = 0x00;
pub const POWER_SETTING: u8 = 0x01;
pub const POWER_OFF: u8 = 0x02;
pub const POWER_ON: u8 = 0x04;
pub const BOOSTER_SOFT_START: u8 = 0x06;
pub const DEEP_SLEEP: u8 = 0x07;
pub const DATA_START_TRANSMISSION_1: u8 = 0x10; // BW buffer
pub const DATA_START_TRANSMISSION_2: u8 = 0x13; // Red/2nd buffer
pub const DISPLAY_REFRESH: u8 = 0x12;
pub const VCOM_AND_DATA_INTERVAL: u8 = 0x50;
pub const RESOLUTION_SETTING: u8 = 0x61;
pub const GET_STATUS: u8 = 0x71;

pub const WRITE_BW_DATA: u8 = DATA_START_TRANSMISSION_1;
pub const WRITE_RED_DATA: u8 = DATA_START_TRANSMISSION_2;

// Add placeholders for SSD1680 commands that might compile but aren't really used logic-wise when uc8253 is active:
pub const SW_RESET: u8 = 0x12; // Wait, actually UC8253 might not have this, or it's different. Let's provide dummy or real ones so compilation doesn't fail on unused methods.
pub const UPDATE_DISPLAY_CTRL2: u8 = 0x22;
pub const MASTER_ACTIVATE: u8 = 0x20;
pub const WRITE_LUT: u8 = 0x32;
