# ShadeOS
## Members:
- Jipa Alexandru-Bogdan - 342C2
- Radu Eduard-Andrei - 345C1

University project to create a minimal Rust OS, made in partnership with my colleague Radu Eduard-Andrei, reuploaded here out of a classroom repo.

## Steps to run the project

1. Clone the repository:

2. Change directory to the project folder:
```bash
cd proiect-shadeos
```

3. Install this rustup toolchain and set it as current:
```bash
rustup toolchain install nightly-2025-03-04
rustup override set nightly-2025-03-04
```

4. Install the required components:
```bash
rustup component add rust-src
rustup component add llvm-tools-preview
cargo install bootimage
sudo apt install build-essential
```

5. Install qemu:
```bash
sudo apt install qemu-system-x86
```

6. Run the project:
```bash
cargo run
```

## Description

The project implements a minimalistic shell that simulates a file system and a user system. The shell supports the following commands:
- `ls [-al]`: List the files and directories in the current directory.
- `cd <path>` : Change the current directory.
- `echo <string> [...<string>]`: Print a message to the console.
- `mkdir <path> [...<path>]`: Create a new directory.
- `touch <path> [...<path>]`: Create a new file.
- `rm [-r] <path> [...<path>]`: Remove a file or directory.
- `su <username> <password>`: Switch to a different user.
- `useradd <username> <password>`: Add a new user.
- `usermod -a|-r <username> <groupname>`: Add or remove a user from a group.
- `groupadd <groupname>`: Add a new group.
- `groupdel <groupname>`: Remove a group.
- `chmod <permissions> <path>`: Change the permissions of a file.
- `chown [<username>] [:<group>] <file>`: Change the owner of a file.
- `clear`: Clear the console.
- `exit`: logout from the current user.

## Architecture

The project an extension of the `Writing an OS in Rust` tutorial. The main components added are:
- A file system that supports directories and files. (Radu Eduard-Andrei)
- A user system that supports multiple users and permissions. (Jipa Alexandru-Bogdan)
- A shell that supports the commands listed above. (Both)

### File system

The file system is implemented a structure of 2 elements:
- `root`: The root directory of the file system.
- `current`: The current directory of the file system.

Directory and File are implemented as variants of an enum. The directory contains a vector of files and directories.

### User system
The user system is implemented as a structure of 2 elements:
- `users`: A vector of users in the system.
- `groups`: A vector of groups in the system.
- `active_user`: The current user of the system.

### Shell
A structure that contains a hash map of commands and a hash map of aliases. It also has a buffer for the current command and a stack of previous commands. It updates on each keystroke and executes the command when the user presses enter.

## Etapa 2

In the second stage we attempted to create a separation between kernel and user space, which we succeded, in that we can enter user space and execute syscalls, but we could not implement a scheduler that can switch between user space processes. We instead implemented a kernel space scheduler that uses context switching to swap functions, run in the kernel.

We also implemented a fat16 driver so we can read and write files with persistence. We used an IDE structure to address the ports of the secondary drive, that was bound to qemu at index 1. With this IDE structure we gained the ability to read sectors from the disk and also write sectors to the disk. We also implemented some operations such as `ls`, `cat`, `mkdir`, `touch`, but did not bind them to the old file system structure, so it is not dynamic.