fn main() {
    
    // Enums
    {
        #[derive(Debug)]
        enum IPAddrType{ // basic enums
            V4, // enum variant
            V6,  // enum variant
        }
        
        let home_ip_type = IPAddrType::V4; // calling variable
        let _work_ip_type = IPAddrType::V6;

        fn get_type(obj: IPAddrType) { // Using enum to define the param type
            println!("IP type: {obj:?}");
        }

        get_type(home_ip_type);
    }

    {
        #[derive(Debug)]
        enum IPAddrType {
            V4(String),  // Enum
            // V4(u8, u8, u8, u8),  // A variant can contain any type and amount of values, structs, primitive types etc.
            V6(String),
        }

        let home_ip = IPAddrType::V4(String::from("127.0.0.1"));
        let _work_ip = IPAddrType::V6(String::from("::1"));
        
        println!("IP is: {:?}", home_ip);
    }

    {
        enum Message {
            Quit,   // No data associated with this variant
            Move { x: i32, y: i32 }, // has named fields, like structs
            Write(String),  // has string only
            ChangeColor(i32, i32, i32), // has three i32 values
        }

        // Just like the Structs you can define functions for enums also
        impl Message {
            fn print_type(&self) {
                match self {
                    Message::Quit => println!("Quit"),
                    Message::Move {x, y} => println!("Move {x} {y}"),
                    Message::Write( x ) => println!("Write {x}"),
                    Message::ChangeColor(..) => println!("ChangeColor"), // .. is to ignore all the paramenter
                }
            }
        }

        let msg = Message::Write(String::from("Siddharth"));
        msg.print_type();
    }

    //-------- Option enum
    {
        // Its included by default and doesn't need to import to the program
        // Rust doesn't have type NULL.
        // Implementation is like:
        //  enum Option<T> { // this <T> thing is a Generics
        //      None,
        //      Some(T),
        //  }
        let _some_num = Some(23); // Its type is Option<i32>
        let _some_char = Some("sid"); // Type is Option<String>

        let _no_num: Option<i32> = None;    // We need to give the type of the variable for the
        // None type, since compiler wont know what would be corresponding type of the Some value.
        //
        // Basically, even when you use the None or Some, it would make the Option object. So if you
        // use Some compiler would know the type of the variable based on value assigned to Some,
        // but when you use the None, compiler wont know what would be type of the T in Option<T>,
        // so it cant make the object of Option<T>
    }

    //-------- Match Flow construct
    {
        // Match is used to match the input to certain patterns and then execute code based on which
        // pattern it matches
        enum Coin {
            Ek,
            Do,
            Paanch,
            Dus,
            Biis,
        }
        
        // We created a enum call Coin, now suppose if I have a object of Coin, and I want to get
        // the value of that Coin. We can use Match for that.

        impl Coin {
            fn get_coin_value(&self) -> u8 {
                match self {            // Match keyword is followed by the Expression, here self is expression.
                    Coin::Ek => 1,      // Each of these lines in Match is called an Arm.
                    Coin::Do => 2,      // It's format is Pattern => some Code that returns value
                    Coin::Paanch => {   // You can have multi line code block surrounded by Curly braces
                        println!("Paanch Rupiye ka sikka.");
                        5
                    },
                    Coin::Dus => 10,
                    Coin::Biis => 20,
                }

                // Every arm should return same data type.
                // We can use println statements also, since they return () type, but just ensure
                //      that every other arm also returns same.
            }

            fn _print_coin_value(&self) {
                match self {
                    Coin::Ek => println!("Ek"),
                    Coin::Do => println!("do"),
                    Coin::Paanch => println!("paanch"),
                    Coin::Dus => println!("Dus"),
                    Coin::Biis => println!("Biss"),
                }
            }
        }

        let some_coin = Coin::Paanch;
        println!("Value of this coin is: {}", some_coin.get_coin_value());
    }

    {
        // Suppose in Some pattern matching you want to use the value contained in the object, you
        // can in following way
        #[derive(Debug)]
        enum MintingLocation {
            Mumbai,
            Kolkata,
            Nodia,
            Hyderabad,
        }

        enum Coin {
            Ek(MintingLocation),
            Do(MintingLocation),
            Dus(MintingLocation),
        }

        fn get_coin_value(coin: Coin) {
            match coin {
                Coin::Ek(location) => println!("Printed at: {:?}", location),
                Coin::Do(location) => println!("Printed at: {:?}", location),
                Coin::Dus(location) => println!("Printed at: {:?}", location),
            }
            // Here the value in the variable passed to this method automatically binds to location
            // var in the Match Arm. This way you can use the value present in the enum
        }

        let some_coin = Coin::Ek(MintingLocation::Nodia);
        
        get_coin_value(some_coin);
    }
    {
        let num = Some(5);

        fn plus_one(num: Option<i32>) -> Option<i32> {
            match num {
                None => None,
                Some(i) => Some(i+1),
            }
        }

        let _six = plus_one(num);
        let _none = plus_one(None);
    }

    //###### Match in Rust is exhaustive i.e. we need to handle all possibilities, i.e. have an Arm
    //          for all possibilities.
    
    {
        let num = 6;
        
        match num {
            2 => println!("number is 2"),
            3 => println!("number is 3"),
            // other => println!("some other number"),
            // if you dont use the other var in the you can replace it with _
            // _ => println!("some other number"),
            other => println!("number is {}", other),
        }
    }
    
}
