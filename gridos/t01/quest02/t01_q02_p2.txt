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
      down A;
      down B;
      while A == "!" {
        left A;
        left B;
      }
    }

    "__" => {
      break;
    }
  }

  right A;
  right B;
}
