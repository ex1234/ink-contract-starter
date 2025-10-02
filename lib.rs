#![cfg_attr(not(feature = "std"), no_std, no_main)]
#[ink::contract]
mod incrementer {
    #[ink(storage)]
    pub struct Incrementer { value: u64 }

    impl Incrementer {
        #[ink(constructor)]
        pub fn new(init: u64) -> Self { Self { value: init } }

        #[ink(message)]
        pub fn get(&self) -> u64 { self.value }

        #[ink(message)]
        pub fn inc(&mut self, by: u64) { self.value = self.value.saturating_add(by); }
    }
}
