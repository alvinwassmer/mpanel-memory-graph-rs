use std::collections::HashMap;
use std::io::BufRead;
use std::ops::Index;

use sysinfo::{System, RefreshKind, MemoryRefreshKind, Disks, Networks, MacAddr};

use crate::config::Config;
use crate::error_handler::{ProgramError, ProgramResult};

pub(crate) struct Stats {
    memory_info: System,
    disks_info: Disks,
    mac_addr: Option<String>,
}

impl Stats {
    pub(crate) fn get_stats(config: &Config) -> ProgramResult<Stats> {
        let memory_info = System::new_with_specifics(
            RefreshKind::new().with_memory(
                MemoryRefreshKind::everything()));
        let disks_info = Disks::new_with_refreshed_list();
        let mac_addr = match config.interface_name.as_deref() {
            Some(name) => match Networks::new_with_refreshed_list().get(name) {
                Some(data) => format_mac_addr(data.mac_address()),
                None => return ProgramResult::Err(
                    ProgramError::NoInterfaceError(name.to_string())),
            },
            None => None,
        };
        ProgramResult::Ok(Stats {
            memory_info,
            disks_info,
            mac_addr
        })
    }

    pub(crate) fn get_and_serialise(&mut self) -> Vec<u8> {
        // Get used disk space
        self.disks_info.refresh();
        // Got to be a HashMap because of Apple/macOS wanting to be special.
        let mut disk_used_spaces = HashMap::new();
        let disks_info = Disks::new_with_refreshed_list();
        for disk in disks_info.iter() {
            disk_used_spaces.insert(disk.name(), disk.total_space() - disk.available_space());
        }
        // Sum it up.
        let mut used_space_sum = 0;
        for (_, used_space) in disk_used_spaces {
            used_space_sum += used_space;
        }
        // Divide to megabytes.
        let disk_used_megabytes = used_space_sum / 1048576;
        // Get memory
        self.memory_info.refresh_memory();
        let memory_used_bytes = self.memory_info.used_memory();
        // Combine strings.
        let mut output_string = format!("{memory_used_bytes} {disk_used_megabytes}");
        if let Some(mac_addr) = &self.mac_addr {
            output_string.push(' ');
            output_string.push_str(mac_addr);
        }
        output_string
    }
}

fn format_mac_addr(mac_addr: MacAddr) -> Option<String> {
    if mac_addr == MacAddr::UNSPECIFIED {
        return None;
    }
    Some(mac_addr.to_string().replace(':', "").to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::format_mac_addr;
    use sysinfo::MacAddr;

    #[test]
    fn mac_addr_is_uppercase_without_colons() {
        assert_eq!(format_mac_addr(MacAddr([0x52, 0x54, 0x00, 0xab, 0xcd, 0xef])),
                   Some("525400ABCDEF".to_string()));
    }

}