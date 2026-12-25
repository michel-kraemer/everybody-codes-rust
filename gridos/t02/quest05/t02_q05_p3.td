# Find a wall to the right and then use right hand rule to follow it. If we
# detect a loop, walk through the wall and find the next one to the right.

var A: ".";
var L: "";
var R: "#?";
var T: "";
var B: ".?";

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
  # find next wall to the right, mark the start point and turn left (i.e. walk
  # upwards)
  while R == "." {
    right ALRTB;
  }
  put A 'o';
  put S 'U';

  loop {
    match SLRTB {
      "U*#o*" | "U*+o*" => {
        # found a loop: the next step upwards would be a starting position
        up ALRTB;
        if N == "1" {
          # we've marked exits, so we can stop here
          break 'outer;
        } else {
          # walk through the wall to the right until the next wall
          put A '.';
          right ALRTB;
          while A == "#" {
            right ALRTB;
          }
          continue 'outer;
        }
      }

      "L**o*" => {
        # found a loop: our right hand does not touch the wall anymore and the
        # next step upwards would be a starting position
        up ALRTB;
        if N == "1" {
          # we've marked exits, so we can stop here
          break 'outer;
        } else {
          # walk through the wall to the right until the next wall
          put A '.';
          right ALRTB;
          while A == "#" {
            right ALRTB;
          }
          continue 'outer;
        }
      }

      "R*o*#" => {
        right ALRTB;
        if B == "#" | "+" {
          # found a loop: our right hand still touches the wall and we've
          # stepped on a starting position
          if N == "1" {
            # we've marked exits, so we can stop here
            break 'outer;
          } else {
            # walk through the wall to the right until the next wall
            put A '.';
            right ALRTB;
            while A == "#" {
              right ALRTB;
            }
            continue 'outer;
          }
        }
      }

      # continue downwards if the right hand touches a wall and the next cell in
      # walking direction is free
      "D#**." | "D#**o" | "D+**." => {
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
      "U*#.*" | "U*+.*" => {
        up ALRTB;
      }

      # turn left if the right hand touches a wall and we're in front of a wall
      "U*##*" | "U*+#*" => {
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
      "L#*#*" | "L#*+*" | "L+*#*" => {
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
      "L**.*" => {
        put S 'U';
        up ALRTB;
      }
    }
  }
}

clear S;
clear N;
