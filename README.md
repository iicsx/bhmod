<div align="center">
<h1>BHMOD</h1>
</div>
<img source="" alt="This is supposed to be an image of the script or a video?">

BHMOD is a CLI tool that aims to make modding Brawlhalla easier by automating repetitive tasks.
Currently, the main goal of this tool is to help with color swaps but additional features are planned.

# Installation
## Prerequisites
- install [FFDec](https://github.com/jindrapetrik/jpexs-decompiler)
	> chances are, you already have this installed 

> [!TIP]
> If you are on Linux, installing FFDec (and running it once) is enough. On Windows, you may want to look into adding the CLI executable to your PATH variable. It is usually located at `C:\Program Files (x86)\FFDec\ffdec-cli.exe` and this tool will look for it there. If the tool can not find the FFDec CLI, add the FFDec installation to your PATH environment variable. 


## To build from source:
- install cargo
```bash
git clone https://github.com/iicsx/bhmod
cd bhmod
cargo build
```

### Windows specific additional prerequisites
- install VS Build Tools 2017 or later, including Visual C++

# Usage
| Command             | Description                                                                            | Features                                                       |
| ------------------- | -------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `bhmod color-gen`   | Generate color scheme file from folder of SVG files                                    | Automatic scanning, sorted output                              |
| `bhmod color-swap`  | Swaps colors in all files in specified folder of SVG files                             | Usage of user defined color-scheme, in-place file-updates      |
| `bhmod svg-replace` | Replaces all SVG sprites in the specified SWF file with files from folder of SVG files | Automatic sprite-detection based on Character ID               |
| `bhmod copyfile`    | Copies an SWF file into the Brawlhalla installation folder                             | Automatic detection of Brawlhalla installation if not provided |

# Typical workflow with this script
- export the sprites you would like to edit as `SVG` files using `FFDec`
- run `bhmod color-gen -s <folder-containing-your-exported-svg-files>`
- copy the generated file `scheme_old.txt` to a new file and name it `scheme_new.txt` (recommended names only, not required)
- replace the color schemes in `scheme_new.txt` with the colors you would like the original colors to be replaced with 
	- (1st color in `scheme_old.txt` will be replaced by 1st color in `scheme_new.txt` etc.)
- run `bhmod color-swap -o <your-old-scheme> -n <your-new-scheme> -s <folder-containing-your-exported-svg-files>
	- `<your-old-scheme>` is the auto-generated color-scheme file
	- `<your-new-scheme>` is the file you edited containing the new color codes
- run `bhmod svg-replace -f <your-swf-file> -s <folder-containing-your-exported-svg-files>`
- (optional) run `bhmod copyfile -f <your-swf-file> -b <path-to-your-brawlhalla-installation>`
	- `-b` is optional but will speed up the script. If you know where Brawlhalla is located (which is likely), you should provide the path here

# Planned
| Command       | Description                                                   | Features |
| ------------- | ------------------------------------------------------------- | -------- |
| `bhmod merge` | Merges two SWF files into one with both modded sprites intact | ?        |

# Tips
This script cannot be 100% accurate due to certain colors being used twice for different elements in an animation in most cases. Due to this, you will most likely still need to edit some files by hand. To do this, I recommend Inkscape as it offers a very intuitive way to work with `SVG` files.
