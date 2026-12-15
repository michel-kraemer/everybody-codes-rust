var A: "ABCD_";
var B: "ABCD_";
var W: "";

up W;
down B;

loop {
  match AB {
    "B_" => {
      print A "P";
      right B;
      continue;
    }

    "AA" => {
      print A "P";
      print B "P";
      continue;
    }
    
    "C_" | "AB" | "BA" => {
      print A "P";
      print B "P";
      print W "P";
      continue;
    }

    "BB" => {
      print W "PPPP";
    }

    "D_" | "AC" | "CA" => {
      print W "PPPPP";
    }

    "BC" | "CB" => {
      print W "PPPPPP";
    }

    "AD" | "DA" => {
      print W "PPPPPPP";
    }

    "BD" | "CC" | "DB" => {
      print W "PPPPPPPP";
    }

    "CD" | "DC" => {
      print W "PPPPPPPPPP";
    }

    "DD" => {
      print W "PPPPPPPPPPPP";
    }

    "__" => {
      break;
    }
  }

  clear A;
  clear B;
  right A;
  right B;
}
