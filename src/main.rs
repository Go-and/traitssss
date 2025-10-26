// 1. Объявляем трейт с методами и реализацией по умолчанию
trait Greeter {
    fn greet(&self) -> String;
    
    // Метод с реализацией по умолчанию
    fn greet_loudly(&self) -> String {
        self.greet().to_uppercase() + "!"
    }
}

// 2. Структура, для которой реализуем трейт
struct Person {
    name: String,
}

// 3. Реализация трейта для структуры Person
impl Greeter for Person {
    fn greet(&self) -> String {
        format!("Hello, my name is {}", self.name)
    }
    
    // greet_loudly использует реализацию по умолчанию
}

// 4. Еще одна структура с другой реализацией
struct Robot;

impl Greeter for Robot {
    fn greet(&self) -> String {
        "Beep boop".to_string()
    }
    
    // Переопределяем реализацию по умолчанию
    fn greet_loudly(&self) -> String {
        "BEEP BOOP!!!".to_string()
    }
}

// 5. Функция с ограничением трейта (trait bound)
fn print_greeting<T: Greeter>(greeter: &T) {
    println!("{}", greeter.greet());
}

// 6. Альтернативный синтаксис с where
fn print_loud_greeting<T>(greeter: &T)
where
    T: Greeter,
{
    println!("{}", greeter.greet_loudly());
}

fn main() {
    let person = Person { name: "Alice".to_string() };
    let robot = Robot;
    
    // 7. Использование трейтов напрямую
    println!("Person: {}", person.greet());
    println!("Robot: {}", robot.greet());
    
    // 8. Использование методов с реализацией по умолчанию
    println!("Loud person: {}", person.greet_loudly());
    println!("Loud robot: {}", robot.greet_loudly());
    
    // 9. Использование функций с trait bounds
    print_greeting(&person);
    print_loud_greeting(&robot);
    
    // 10. Диспетчеризация (статическая vs динамическая)
    // Статическая (мономорфизация)
    static_dispatch(&person);
    // Динамическая (через trait object)
    dynamic_dispatch(&robot);
}

// 11. Статическая диспетчеризация
fn static_dispatch<T: Greeter>(greeter: &T) {
    println!("Static: {}", greeter.greet());
}

// 12. Динамическая диспетчеризация
fn dynamic_dispatch(greeter: &dyn Greeter) {
    println!("Dynamic: {}", greeter.greet());
}
