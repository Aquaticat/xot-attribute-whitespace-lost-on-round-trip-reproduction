use xot::Xot;

fn main() {
    let mut xot = Xot::new();
    let root = xot.parse(r#"<r v="a&#9;b&#10;c&#13;d"/>"#).unwrap();
    let out = xot.to_string(root).unwrap();
    println!("{out:?}"); // "<r v=\"a\tb\nc\rd\"/>"

    let again = xot.parse(&out).unwrap();
    let element = xot.document_element(again).unwrap();
    let v = xot.name("v").unwrap();
    println!("{:?}", xot.get_attribute(element, v)); // Some("a b c d"), was "a\tb\nc\rd"
}
