var A: "#=|";
var B: "#=|";

right B;

loop {
  loop {
    match AB {
      "#|" => {
        break;
      }
      "=|" => {
        put A '|';
        put B '_';
        break;
      }
    }
    right A;
    right B;
  }

  loop {
    match A {
      "!" => {
        left A;
        left B;
      }
      "_" => {
        right A;
        right B;
        break;
      }
    }
  }

  down A;
  down B;

  match AB {
    "__" => {
      break;
    }
  }
}
