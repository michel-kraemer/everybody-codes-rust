# Similar to `t02_q05_p3.td` but we find a wall to the left instead. This
# requires slightly fewer states and rules but more steps.

var A: ".";
var L: "#?";
var R: ".";
var T: ".?";
var B: "";

var S: "";
var N: "_";

# create stack
while S == "!" {
  down SN;
}
down N;

# create cursor
left L;
right R;
up T;
down B;

'outer: loop {
  # find next wall to the left, mark the start point and turn left (i.e. walk
  # downwards)
  while L == "." {
    left ALRTB;
  }
  put A 'o';
  put S 'D';

  loop {
    match SLRTB {
      "D#**o" | "D+**o" => {
        # found a loop: the next step downwards would be a starting position
        if N == "1" {
          # we've marked exits, so we can stop here
          break 'outer;
        } else {
          # walk through the wall to the left until the next wall
          left ALRTB;
          while A == "#" {
            left ALRTB;
          }
          continue 'outer;
        }
      }

      "R***o" => {
        # found a loop: our right hand does not touch the wall anymore and the
        # next step downwards would be a starting position
        down ALRTB;
        if N == "1" {
          # we've marked exits, so we can stop here
          break 'outer;
        } else {
          # walk through the wall to the left until the next wall
          put A '.';
          left ALRTB;
          while A == "#" {
            left ALRTB;
          }
          continue 'outer;
        }
      }

      "Lo*#*" => {
        left ALRTB;
        if T == "#" | "+" {
          # found a loop: our right hand still touches the wall and we've
          # stepped on a starting position
          if N == "1" {
            # we've marked exits, so we can stop heres
            break 'outer;
          } else {
            # walk through the wall to the left until the next wall
            put A '.';
            left ALRTB;
            while A == "#" {
              left ALRTB;
            }
            continue 'outer;
          }
        }
      }

      # continue downwards if the right hand touches a wall and the next cell in
      # walking direction is free
      "D#**." | "D+**." => {
        down ALRTB;
      }

      # turn left if the right hand touches a wall and we're in front of a wall
      "D#**#" | "D+**#" => {
        put S 'R';
      }

      # if the right hand touches an exit and the next cell in walking direction
      # is free, mark the exit and continue downwards
      "D?**." => {
        put L '+';
        put N '1';
        down ALRTB;
      }

      # if the right hand touches an exit and we're in front of a wall, mark the
      # exit and turn left
      "D?**#" => {
        put L '+';
        put N '1';
        put S 'R';
      }

      # if the right hand touches a wall and we're in front of an exit, mark the
      # exit and turn left
      "D#**?" => {
        put B '+';
        put N '1';
        put S 'R';
      }

      # if the right hand does not touch a wall anymore, turn right
      "D.***" => {
        put S 'L';
        left ALRTB;
      }

      # continue to the right if the right hand touches a wall and the next cell
      # in walking direction is free
      "R*.*#" | "R*.*+" => {
        right ALRTB;
      }

      # turn left if the right hand touches a wall and we're in front of a wall
      "R*#*#" | "R*#.+" => {
        put S 'U';
      }

      # if the right hand touches an exit and the next cell in walking direction
      # is free, mark the exit and continue to the right
      "R*.*?" => {
        put B '+';
        put N '1';
        right ALRTB;
      }

      # if the right hand touches an exit and we're in front of a wall, mark the
      # exit and turn left
      "R*#*?" => {
        put B '+';
        put N '1';
        put S 'U';
      }

      # if the right hand touches a wall and we're in front of an exit, mark the
      # exit and turn left
      "R*?*#" => {
        put R '+';
        put N '1';
        put S 'U';
      }

      # if the right hand does not touch a wall anymore, turn right
      "R***." => {
        put S 'D';
        down ALRTB;
      }

      # continue upwards if the right hand touches a wall and the next cell in
      # walking direction is free
      "U*#.*" | "U*#o*" | "U*+.*" => {
        up ALRTB;
      }

      # turn left if the right hand touches a wall and we're in front of a wall
      "U*##*" | "U*+#*" | "U*#+*" => {
        put S 'L';
      }

      # if the right hand touches an exit and the next cell in walking direction
      # is free, mark the exit and continue upwards
      "U*?.*" => {
        put R '+';
        put N '1';
        up ALRTB;
      }

      # if the right hand touches an exit and we're in front of a wall, mark the
      # exit and turn left
      "U*?#*" => {
        put R '+';
        put N '1';
        put S 'L';
      }

      # if the right hand touches a wall and we're in front of an exit, mark the
      # exit and turn left
      "U*#?*" => {
        put T '+';
        put N '1';
        put S 'L';
      }

      # if the right hand does not touch a wall anymore, turn right
      "U*.**" => {
        put S 'R';
        right ALRTB;
      }

      # continue to the left if the right hand touches a wall and the next cell
      # in walking direction is free
      "L.*#*" | "L.*+*" => {
        left ALRTB;
      }

      # turn left if the right hand touches a wall and we're in front of a wall
      "L#*#*" | "L#*+*" => {
        put S 'D';
      }

      # if the right hand touches an exit and the next cell in walking direction
      # is free, mark the exit and continue to the left
      "L.*?*" => {
        put T '+';
        put N '1';
        left ALRTB;
      }

      # if the right hand touches an exit and we're in front of a wall, mark the
      # exit and turn left
      "L#*?*" => {
        put T '+';
        put N '1';
        put S 'D';
      }

      # if the right hand touches a wall and we're in front of an exit, mark the
      # exit and turn left
      "L?*#*" => {
        put L '+';
        put N '1';
        put S 'D';
      }

      # if the right hand does not touch a wall anymore, turn right
      "L**.*" | "L**o*" => {
        put S 'U';
        up ALRTB;
      }
    }
  }
}

clear S;
clear N;
