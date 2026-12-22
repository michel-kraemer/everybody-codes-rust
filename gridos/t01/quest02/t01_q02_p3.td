var A: "AB_";
var B: "_";
var C: "AB_";
var W: "";

up W;
right B;
down C;

loop {
  if AC == "AA" | "BB" {
    print W "@";
  }

  match AB {
    "AA" | "BB" => {
      put A '@';
    }

    "AB" | "BA" => {
      clear A;
    }

    "!_" => {
      clear A;
      down ABC;
      while A == "!" {
        left ABC;
      }
    }

    "__" => {
      break;
    }
  }

  right ABC;
}
