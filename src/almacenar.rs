fn main(){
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