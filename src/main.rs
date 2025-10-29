fn main(){
    /* 
    let mut x:i32 = 10;
    println!("el valor de x es: {}",x);
    //Variables
    let my_string: &str ="Este es una cadena de texto";
    println!("variable:{my_string}");
    //mut hace a la variable una variable multable osea que se puede cambiar
    //let sirve para crear variables pero no multables
    x = 20;
    //constantes
    const PI:f32 = 3.1416;
    println!("el valor de PI es: {}",PI);
    //Sombrero de copa
    let x = x + 5;
    println!("el nuevo valor de x es: {}",x);
    //Sombreado de variable
    let my_string = my_string.len();
    println!("el nuevo valor de my_string es: {}",my_string);   
    //Tipos de datos
    let entero:i32 = 15;
    let flotante:f64 = 3.14;
    let booleano:bool = true;
    let caracter:char = 'A';
    println!("entero: {}, flotante: {}, booleano: {}, caracter: {}",entero, flotante, booleano, caracter);      
    //Tuplas
    let tupla:(i32, f64, char) = (10, 3.14, 'A');
    let (a, b, c) = tupla;
    println!("tupla: a = {}, b = {}, c = {}", a, b, c);
    //Arrays
    let array:[i32; 5] = [1, 2, 3, 4, 5];
    println!("array: {:?}", array);
    //Acceso a elementos del array
    println!("primer elemento del array: {}", array[0]);    
    //Vectores
    let mut vector:Vec<i32> = vec![1, 2, 3];
    vector.push(4);
    println!("vector: {:?}", vector);
    //Acceso a elementos del vector
    println!("segundo elemento del vector: {}", vector[1]); 
    //Cadenas de texto
    let mut cadena:String = String::from("Hola");
    cadena.push_str(", mundo!");
    println!("cadena: {}", cadena); 
    //Acceso a caracteres de la cadena
    println!("primer caracter de la cadena: {}", cadena.chars().nth(0).unwrap());
    //Rebanado de cadenas
    let rebanado = &cadena[0..4];
    println!("rebanado de la cadena: {}", rebanado);
    */
    
    //contrato que almacene un valor y lo devuelva
    let mut valor: i32 = 0;
    //funcion para almacenar un valor
    fn almacenar_valor(valor: &mut i32, nuevo_valor: i32)
    {
        *valor = nuevo_valor;
    }
    //funcion para devolver el valor almacenado
    fn devolver_valor(valor: &i32) -> i32
    {
        *valor
    }
    //almacenar un valor
    almacenar_valor(&mut valor, 42);
    //devolver el valor almacenado
    let valor_almacenado = devolver_valor(&valor);
    println!("El valor almacenado es: {}", valor_almacenado);
    


}