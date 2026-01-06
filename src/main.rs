fn main() {
    println!("Hello, world!");
}

/*fungsi yang akan di test */
fn add(a: i32, b: i32) -> i32{
    a + b
}

/*Test function */
#[test]
fn test_add() {
    let r = add(1, 2); // buatkan terlebih dahulu variable nya

    assert_eq!(r, 3, "Should result 3"); // assert eq digunakan untuk membandingkan apakah left dan right sama?
}

/*ada juga test function yang mengharapkan akan terjadi panic */
fn connect_database(host: String, port: u32){
    if host.eq("localhost") {
        panic!("Cant connect to localhost")
    } else {
        println!("Succes connect to {}: {}", host, port)
    }
} 

// Test akan sukses jika terjadi panic
#[test]
#[should_panic]
fn test_connect_database() {
    connect_database("localhost".to_string(), 8888);
}


// test ignore digunakan kalau fungsinya belum selesai atau masih banyak bug
#[test]
#[ignore = "kontol"]
fn test_ignored() {
    println!("This test ignored")
}

/*Test result adalah test yang mengembalikan nilai result */

#[test]
fn test_add_again() -> Result<(), String> {
    let hasil = add(1, 2);
    if hasil == 3 {
        Ok(())
    } else {
        Err("Gagal nih".to_string())
    }
}

