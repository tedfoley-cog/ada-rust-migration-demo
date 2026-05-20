-----------------------------------------------------------------------
--  Math_Utils -- Common mathematical utilities for the Track
--                Management Subsystem.
--
--  Provides clamping, normalization, and angular arithmetic that
--  are used across multiple packages.
-----------------------------------------------------------------------

with Track_Types;  use Track_Types;

package Math_Utils is

   Pi : constant Long_Float := 3.14159_26535_89793_23846;

   function Clamp
     (Value : Long_Float;
      Lo    : Long_Float;
      Hi    : Long_Float) return Long_Float;
   --  Restrict Value to the range [Lo .. Hi].

   function Normalize_Angle (Angle : Radians) return Radians;
   --  Wrap an angle to the range (-Pi .. Pi].

   function Degrees_To_Radians (Deg : Long_Float) return Radians;
   function Radians_To_Degrees (Rad : Radians)    return Long_Float;

   function Heading
     (Dx : Meters; Dy : Meters) return Radians;
   --  Compute the bearing from north (clockwise positive) given
   --  east (Dx) and north (Dy) displacement components.

   function Speed
     (Vx : Meters_Per_Second;
      Vy : Meters_Per_Second) return Meters_Per_Second;
   --  Magnitude of 2-D velocity vector.

end Math_Utils;
