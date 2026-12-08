// Call stack for subroutine return addresses (2NNN pushes, 00EE pops).
// The original COSMAC VIP allowed 16 levels of nesting.
const STACK_SIZE: usize = 16;

pub struct Stack {
    entries: [u16; STACK_SIZE],
    len: usize, // aka SP - Stack pointer
}

impl Stack {
    pub fn new() -> Self {
        Stack {
            entries: [0; STACK_SIZE],
            len: 0,
        }
    }

    pub fn push(&mut self, addr: u16) -> Result<(), String> {
        if self.len == STACK_SIZE {
            return Err(format!("stack overflow: more than {STACK_SIZE} nested calls"));
        }
        self.entries[self.len] = addr;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<u16, String> {
        if self.len == 0 {
            return Err("stack underflow: return (00EE) with empty stack".to_string());
        }
        self.len -= 1;
        Ok(self.entries[self.len])
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_is_lifo() {
        let mut stack = Stack::new();
        stack.push(0x200).unwrap();
        stack.push(0x300).unwrap();
        assert_eq!(stack.pop(), Ok(0x300));
        assert_eq!(stack.pop(), Ok(0x200));
    }

    #[test]
    fn pop_empty_is_error() {
        assert!(Stack::new().pop().is_err());
    }

    #[test]
    fn push_past_capacity_is_error() {
        let mut stack = Stack::new();
        for i in 0..STACK_SIZE {
            stack.push(i as u16).unwrap();
        }
        assert!(stack.push(0).is_err());
    }
}
