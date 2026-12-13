<h1 align="center">Cheat Engine - Memory Scanner and Script Patcher on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Cheat Engine - memory scanner, value editor, Lua scripting, pointer scan</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cheat Engine on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Open Install Guide</h2>

<p align="center">
  <a href="https://loopstonebest.github.io/cheat-engine/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cheat Engine

Cheat Engine is an open-source memory scanner and debugger for Windows, maintained by the Cheat Engine project. It attaches to running processes, locates stored values, edits them, and patches executable code through an integrated Lua scripting engine and assembler.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 2 GB | 8 GB |
| GPU | Any DirectX 9 capable | DirectX 11 capable |
| Storage | 150 MB free | 500 MB free |
| Other | Administrator rights for process attach | 64-bit target process for pointer scans |

## Recipes

### Recipe 1: Scan for and freeze a health value

Locate a decreasing numeric value and pin it in place.

1. Open Cheat Engine, click the glowing computer icon, and select the target process.
2. Enter the current value in the Value box, set Scan Type to Exact Value, and click First Scan.
3. Take damage in the game, enter the new value, and click Next Scan.
4. Double-click the remaining address to add it to the list, then tick its Active checkbox to freeze it.

**Gotcha:** If the value is stored as a float, change Value Type to Float before the first scan or the result list stays empty.

### Recipe 2: Save and reload a cheat table

Build a `.CT` table you can reuse without rescanning.

1. After adding addresses, click File, then Save As, and choose the `.CT` extension.
2. Give the table a name and confirm the save.
3. On the next session, click File, then Load, and pick the `.CT` file.
4. Reattach the process with the computer icon so the addresses resolve again.

**Gotcha:** A table saved against one process build usually breaks after a game update, because module offsets shift.

### Recipe 3: Find a stable pointer path

Resolve an address that survives restarts by tracing pointers.

1. Right-click an address in the list and choose Pointer scan for this address.
2. Set the maximum level to 5 and click OK to write the scan results to a `.PTR` file.
3. Restart the target, load the saved pointer map, and click Rescan memory.
4. Keep the narrowest offsets that still resolve, then add those to the table.

**Gotcha:** Pointer scans on a 64-bit process need the 64-bit build of Cheat Engine and a matching pointer map, or every candidate drops out.

### Recipe 4: Patch an instruction with the assembler

Change a single instruction so a value is not consumed.

1. Right-click an address and choose Find out what accesses this address.
2. Read the disassembler window, note the instruction, and click Show disassembler.
3. Select Tools, then Auto Assemble, and write the AOB injection block.
4. Click Execute, then File, then Assign to current cheat table to keep it.

**Gotcha:** Patched opcodes get overwritten when the target reloads a code section, so bind the script to a toggle rather than running it once.

### Recipe 5: Run a Lua script on table load
​
Automate setup steps that run whenever the table opens.
​
1. In the table editor, click Table, then Show Cheat Table Lua Script.
2. Write the Lua calls, for example `openProcess("game.exe")`.
3. Click Execute script to test it against the running target.
4. Save the table so the script is embedded and runs on every load.

**Gotcha:** Scripts that call `openProcess` fail silently if Cheat Engine is not running with administrator rights.

### Recipe 6: Search for an unknown changing value

Find a value when you cannot read it on screen.

1. Set Scan Type to Unknown initial value and click First Scan.
2. Change the value in the target, set Scan Type to Increased value or Decreased value, and click Next Scan.
3. Repeat until the result count is small.
4. Double-click the surviving addresses to inspect them in the list.

**Gotcha:** Unknown-value scans allocate a large result buffer, so set the memory scan options to the target module range instead of the whole address space.

## FAQ

### How do I attach Cheat Engine to a process running as administrator?

Launch Cheat Engine with elevated rights by right-clicking its shortcut and choosing Run as administrator, otherwise the process list hides higher-integrity processes.

### Why does my address point to a different value after a restart?

The address was static but the process loaded at a different base, so replace it with a pointer path found through a pointer scan.

### Can I use Cheat Engine on 64-bit games?

Yes, use the 64-bit Cheat Engine executable and match the target architecture, since 32-bit builds cannot open 64-bit processes.

### What does the speedhack slider actually change?

It scales the timing functions the target uses, so the process appears to run faster or slower without altering memory values.

## Notes

Cheat Engine is an open-source project distributed by the Cheat Engine project. Windows is a trademark of Microsoft Corporation. Game and software names mentioned belong to their respective owners, and use of Cheat Engine may conflict with the terms of service of the software being examined.

<!-- m:a2a04df38c -->

