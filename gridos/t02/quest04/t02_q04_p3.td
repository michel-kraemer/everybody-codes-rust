var A: "=|V_+";
var B: "=|V_+";

var D: "=|V_+";
var E: "=|V_+";

up D;
up E;
up E;
print D "=";
print E "=";

down B;
loop {
  while B == "|" {
    down B;
  }

  loop {
    while D == "_" | "V" {
      clear D;
      left D;
    }
    right D;
  
    while E == "_" | "V" {
      clear E;
      left E;
    }
    right E;

    down A;
    while A == "|" {
      match B {
        "V" => {
          put B 'V';
          print E "V";
        }
        "_" => {
          put B '+';
          print D "V";
        }
      }
      down AB;
    }

    if B == "_" {
      break;
    }

    up A;
    while A == "|" {
      up A;
    }
  }

  down E;
  if E == "V" {
    up AB;
    while A == "|" {
      clear B;
      up AB;
    }
    if B == "|" {
      down AB;
      while A == "|" {
        put B 'V';
        down AB;
      }
    }
  }
  up E;

  up B;
  while B == "+" {
    put B 'V';
    up B;
  }

  while D == "_" | "V" {
    clear D;
    left D;
  }
  right D;
  
  while E == "_" | "V" {
    clear E;
    left E;
  }
  right E;

  while A == "_" | "V" | "|" {
    up A;
  }
  while B == "_" | "V" | "|"{
    up B;
  }
  right AB;
  down B;

  while B == "_" {
    if A == "_" {
      break;
    }
    right AB;
  }
  if A == "_" {
    break;
  }
}

left DE;
clear D;
clear E;
