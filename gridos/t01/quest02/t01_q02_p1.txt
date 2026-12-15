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
      break;
    }
  }

  right A;
  right B;
}
