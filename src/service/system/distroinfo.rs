
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistroFromKernel {
    Ubuntu,
    Knoppix,
    Debian,
    ArchLinux,
    Fedora,
    RHEL,
    OpenSUSE,
    Mandriva,
    Gentoo,
    Unknown,
}

impl DistroFromKernel {
    /// Detect the Linux distribution using /etc/os-release.
    pub fn detect() -> Self {
        Self::from_os_release("/etc/os-release")
    }

    /// Detect a distribution from an os-release file.
    ///
    /// Public visibility also makes testing with temporary files easy.
    pub fn from_os_release<P: AsRef<Path>>(path: P) -> Self {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(_) => return Self::Unknown,
        };

        Self::from_os_release_str(&contents)
    }

    /// Parse os-release contents.
    pub fn from_os_release_str(contents: &str) -> Self {
        let mut id = "";
        let mut id_like = "";

        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };

            let value = value.trim().trim_matches('"').trim_matches('\'');

            match key.trim() {
                "ID" => id = value,
                "ID_LIKE" => id_like = value,
                _ => {}
            }
        }

        // Prefer the actual distribution ID over its family.
        Self::from_ids(id, id_like)
    }

    fn from_ids(id: &str, id_like: &str) -> Self {
        let id = id.to_ascii_lowercase();
        let family = id_like.to_ascii_lowercase();

        match id.as_str() {
            "ubuntu" | "linuxmint" | "pop" | "elementary" => {
                Self::Ubuntu
            }
            "knoppix" => Self::Knoppix,
            "debian" | "raspbian" => Self::Debian,
            "arch" | "manjaro" | "endeavouros" | "artix" => {
                Self::ArchLinux
            }
            "fedora" => Self::Fedora,
            "rhel" | "redhat" | "centos" | "rocky"
            | "almalinux" | "ol" => Self::RHEL,
            "opensuse" | "opensuse-leap" | "opensuse-tumbleweed"
            | "sles" | "sled" => Self::OpenSUSE,
            "mandriva" | "mageia" | "rosa" => Self::Mandriva,
            "gentoo" | "funtoo" => Self::Gentoo,
            _ => {
                // Fallback for derivatives with an unfamiliar ID.
                let families: Vec<&str> = family.split_whitespace().collect();

                if families.iter().any(|v| {
                    matches!(*v, "ubuntu")
                }) {
                    Self::Ubuntu
                } else if families.iter().any(|v| {
                    matches!(*v, "debian")
                }) {
                    Self::Debian
                } else if families.iter().any(|v| {
                    matches!(*v, "arch")
                }) {
                    Self::ArchLinux
                } else if families.iter().any(|v| {
                    matches!(*v, "fedora")
                }) {
                    Self::Fedora
                } else if families.iter().any(|v| {
                    matches!(*v, "rhel" | "centos")
                }) {
                    Self::RHEL
                } else if families.iter().any(|v| {
                    matches!(*v, "suse" | "opensuse")
                }) {
                    Self::OpenSUSE
                } else if families.iter().any(|v| {
                    matches!(*v, "gentoo")
                }) {
                    Self::Gentoo
                } else {
                    Self::Unknown
                }
            }
        }
    }

    /// Return the Nerd Font glyph for this distribution.
    ///
    /// Requires a font containing the Font Logos glyph set.
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Ubuntu => "\u{f31b}",
            Self::Knoppix => "\u{f306}", // Debian-family fallback
            Self::Debian => "\u{f306}",
            Self::ArchLinux => "\u{f303}",
            Self::Fedora => "\u{f30a}",
            Self::RHEL => "\u{f316}",
            Self::OpenSUSE => "\u{f314}",
            Self::Mandriva => "\u{f312}",
            Self::Gentoo => "\u{f30d}",
            Self::Unknown => "\u{f17c}", // Generic Linux icon
        }
    }

    /// Return a human-readable distribution name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ubuntu => "Ubuntu",
            Self::Knoppix => "Knoppix",
            Self::Debian => "Debian",
            Self::ArchLinux => "Arch Linux",
            Self::Fedora => "Fedora",
            Self::RHEL => "Red Hat Enterprise Linux",
            Self::OpenSUSE => "openSUSE",
            Self::Mandriva => "Mandriva",
            Self::Gentoo => "Gentoo",
            Self::Unknown => "Unknown Linux",
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_ubuntu() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "NAME=\"Ubuntu\"\nID=ubuntu\n"
            ),
            DistroFromKernel::Ubuntu
        );
    }

    #[test]
    fn detects_arch_linux() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "NAME=\"Arch Linux\"\nID=arch\n"
            ),
            DistroFromKernel::ArchLinux
        );
    }

    #[test]
    fn detects_debian() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "ID=debian\n"
            ),
            DistroFromKernel::Debian
        );
    }

    #[test]
    fn detects_fedora() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "ID=fedora\n"
            ),
            DistroFromKernel::Fedora
        );
    }

    #[test]
    fn detects_opensuse_tumbleweed() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "ID=opensuse-tumbleweed\n"
            ),
            DistroFromKernel::OpenSUSE
        );
    }

    #[test]
    fn detects_rhel_derivative() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "ID=rocky\nID_LIKE=\"rhel centos fedora\"\n"
            ),
            DistroFromKernel::RHEL
        );
    }

    #[test]
    fn detects_derivative_using_id_like() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "ID=my-custom-distro\nID_LIKE=\"arch\"\n"
            ),
            DistroFromKernel::ArchLinux
        );
    }

    #[test]
    fn unknown_distribution_is_safe() {
        assert_eq!(
            DistroFromKernel::from_os_release_str(
                "ID=my_unknown_distro\n"
            ),
            DistroFromKernel::Unknown
        );
    }

    #[test]
    fn missing_file_returns_unknown() {
        assert_eq!(
            DistroFromKernel::from_os_release(
                "/nonexistent/os-release"
            ),
            DistroFromKernel::Unknown
        );
    }

    #[test]
    fn every_distribution_has_an_icon_and_name() {
        let distros = [
            DistroFromKernel::Ubuntu,
            DistroFromKernel::Knoppix,
            DistroFromKernel::Debian,
            DistroFromKernel::ArchLinux,
            DistroFromKernel::Fedora,
            DistroFromKernel::RHEL,
            DistroFromKernel::OpenSUSE,
            DistroFromKernel::Mandriva,
            DistroFromKernel::Gentoo,
            DistroFromKernel::Unknown,
        ];

        for distro in distros {
            assert!(!distro.icon().is_empty());
            assert!(!distro.name().is_empty());
        }
    }
}
