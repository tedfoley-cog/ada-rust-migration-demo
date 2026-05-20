-----------------------------------------------------------------------
--  Math_Utils -- Body
-----------------------------------------------------------------------

with Ada.Numerics.Long_Elementary_Functions;

package body Math_Utils is

   package EF renames Ada.Numerics.Long_Elementary_Functions;

   ----------------------------------------------------------------
   function Clamp
     (Value : Long_Float;
      Lo    : Long_Float;
      Hi    : Long_Float) return Long_Float
   is
   begin
      if Value < Lo then
         return Lo;
      elsif Value > Hi then
         return Hi;
      else
         return Value;
      end if;
   end Clamp;

   ----------------------------------------------------------------
   function Normalize_Angle (Angle : Radians) return Radians is
      A : Long_Float := Long_Float (Angle);
   begin
      while A > Pi loop
         A := A - 2.0 * Pi;
      end loop;
      while A <= -Pi loop
         A := A + 2.0 * Pi;
      end loop;
      return Radians (A);
   end Normalize_Angle;

   ----------------------------------------------------------------
   function Degrees_To_Radians (Deg : Long_Float) return Radians is
   begin
      return Radians (Deg * Pi / 180.0);
   end Degrees_To_Radians;

   ----------------------------------------------------------------
   function Radians_To_Degrees (Rad : Radians) return Long_Float is
   begin
      return Long_Float (Rad) * 180.0 / Pi;
   end Radians_To_Degrees;

   ----------------------------------------------------------------
   function Heading
     (Dx : Meters; Dy : Meters) return Radians
   is
   begin
      return Normalize_Angle
        (Radians (EF.Arctan (Long_Float (Dx), Long_Float (Dy))));
   end Heading;

   ----------------------------------------------------------------
   function Speed
     (Vx : Meters_Per_Second;
      Vy : Meters_Per_Second) return Meters_Per_Second
   is
   begin
      return Meters_Per_Second
        (EF.Sqrt (Long_Float (Vx) * Long_Float (Vx) +
                  Long_Float (Vy) * Long_Float (Vy)));
   end Speed;

end Math_Utils;
