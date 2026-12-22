var A: "#";
var B: "";

right B;

loop {
  loop {
    match AB {
      "#|" => {
        right AB;
        break;
      }
      "=|" => {
        put A '|';
        clear B;
        break;
      }
      "#=" | "==" => {}
    }
    right AB;
  }

  left AB;
  while A == "=" {
    left AB;
  }
  down AB;

  if AB == "__" {
    break;
  }
}
