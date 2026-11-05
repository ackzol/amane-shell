# Amane Configuration

# ~/.config/amane/config.toml

# --------------------------------------------------

# Compositor

# --------------------------------------------------

compositor = "hyprland"

# Available: "niri", "hyprland", "sway"

# --------------------------------------------------

# Animation

# --------------------------------------------------

[animation]
enabled = true
preset = "SwingInRight"
duration = 650 # milliseconds

# Examples:

# "NoAnimation"

# "FadeIn"

# "FadeInTop"

# "FadeInBottom"

# "FadeInLeft"

# "FadeInRight"

# "SlideInTop"

# "SlideInBottom"

# "SlideInLeft"

# "SlideInRight"

# "ScaleInCenter"

# "ScaleInTop"

# "ScaleInBottom"

# "FlipInX"

# "FlipInY"

# "SwingInRight"

# "BounceIn"

# "RollIn"

# "SwirlIn"

# "TiltInTR"

# "TiltInTL"

# "TiltInBR"

# "TiltInBL"

# --------------------------------------------------

# Shader Configuration

# --------------------------------------------------

[shader]
use_shader = true

# Custom WGSL shader path.

# If omitted, Amane uses its built-in shader.

custom_shader = "~/.config/amane/shaders/glass.wgsl"

# Wallpaper used for wallpaper-based theme generation.

wallpaper = "~/.config/amane/wallpapers/wallpaper.jpg"

opacity = 0.95
blur = true

# --------------------------------------------------

# Appearance

# --------------------------------------------------

[appearance]
round = 16.0
border_size = 1.0
opacity = 1.0

# Used when shader.use_shader = false.

# This provides the default solid dark theme.

[appearance.dark_theme]
background = "#111318"
surface = "#1A1D24"
foreground = "#E6E8EF"
border = "#303541"
accent = "#8BA8FF"

# --------------------------------------------------

# Monitor Configuration

# --------------------------------------------------

[[monitors]]
name = "eDP-1"
scale = 1.0
refresh_rate = 144
enabled = true
opacity = 0.95

[[monitors]]
name = "HDMI-A-1"
scale = 1.0
refresh_rate = 60
enabled = true
opacity = 1.0

# --------------------------------------------------

# Keybindings

# --------------------------------------------------

[keybinds]
toggle_system = "SUPER, I"
toggle_about = "SUPER, A"
toggle_launcher = "SUPER, SPACE"
close_panels = "ESC"
