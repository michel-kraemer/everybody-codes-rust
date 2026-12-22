var A: "";
var B: "";

right B;

loop {
  match AB {
    "AA" | "BB" => {
      put A '@';
    }

    "AB" | "BA" => {
      clear A;
    }

    "!_" => {
      clear A;
      down AB;
      while A == "!" {
        left AB;
      }
    }

    "__" => {
      break;
    }
  }

  right AB;
}
