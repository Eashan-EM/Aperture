# Introduction

This project was created becuase I wanted a way to download wallpaper images from multiple backend API's

# Configuration

The configuration file will be found in `~/.config/Aperture/config.toml`

From the file extension, it can be identified that it uses the TOML format

> Required Fields
>
> The only required fields are `savedFolder` and `preferences`

An example configuration:
```toml
savedFolder = "/home/amy/Pictures/wallpapers"
```

| Field | Type | Description |
|  ---  |  --- |     ---     |
| `savedFolder` | String | Absolute Path to folder where downloaded wallpapers must be saved |