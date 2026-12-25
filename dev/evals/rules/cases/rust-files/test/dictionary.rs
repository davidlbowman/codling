// needs: memmap2
use memmap2::Mmap;
use std::fs::File;
use std::io;

pub struct Dictionary {
    words: Mmap,
}

impl Dictionary {
    pub fn new(list: &File) -> io::Result<Self> {
        // SAFETY: the word list is installed with the program and never changes.
        let words = unsafe { Mmap::map(list)? }; //~
        Ok(Self { words })
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.split(|byte| *byte == b'\n').any(|line| line == word.as_bytes())
    }
}

pub fn suggestions<'a>(dictionary: &Dictionary, words: &[&'a str]) -> Vec<&'a str> {
    words.iter().copied().filter(|word| dictionary.contains(word)).collect()
}

pub fn system() -> io::Result<Dictionary> {
    ["/usr/share/dict/words", "/usr/dict/words"]
        .iter()
        .find_map(|path| File::open(path).ok()) //~
        .ok_or_else(|| io::ErrorKind::NotFound.into())
        .and_then(|list| Dictionary::new(&list))
}
