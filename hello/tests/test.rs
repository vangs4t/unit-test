#[cfg(test)] // tambahkan config test
#[test] // nama file modul test harus tests
fn test_say_hello(){
    let result = hello::say_hello("Naufal");
    assert_eq!(result, "Hello Naufal".to_string());
}