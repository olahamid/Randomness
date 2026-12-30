// openoptions: it lets you add strict sanity checks before opening a file.
use std::fs::OpenOptions;
// io gives use error type, IO.RESULT, Io. error
use std::io::{self, Read};

use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};

// open a /dev/urandom safely 
pub fn random_bytes_safer(buf: &mut [u8]) -> io::Result<()> {
    // the openoption new is used here to create a blank set of rules for opening a file, in this context for prng bits
    let mut file = match OpenOptions::new()
    // rule 1: read only to be true
        .read(true)
        // // `custom_flags(...)` lets us pass raw low-level Linux/Unix kernel flags
        // libc: is a library containing c constant from the os kernel
        // - `O_NOFOLLOW`: Refuse to open if `/dev/urandom` is a shortcut (symlink) pointing
        //   to a fake file planted by an attacker.
        // - `O_CLOEXEC`: Automatically close this file if our program spawns a child program
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        // now ask kernel to open a /dev/urandom using the rules set on openoption
        .open("/dev/urandom") {
            // if openinf suceed unwrap and store it in f 
            Ok(f) => f,
            // if not error
            Err(e) => return Err(e),
        };

        // ask kernel for the file system property/metadata(size, permissions, types, etc)
        let metadata =  match file.metadata() {
            Ok(m) => m,
            Err(e) => return Err(e),
        };
    // let metadata2 = file.metadata().unwrap();
    // let f_type = metadata.file_type();
    // let is_char = f_types.is_char_device();

        // read from kernel until every bytes slot is completely filled in buf is filled up, if it pauses half way read exact untill its full
        match file.read_exact(buf) {
            Ok(_) => return Ok(()), // every  thing works return Okay if not, returns error. 
            Err(e) => return Err((e)),
        }
        
}

