-----------------------------------------------------------------------
--  Coordinate_Transform -- Body
-----------------------------------------------------------------------

with Ada.Numerics.Long_Elementary_Functions;
with Track_Types;  use Track_Types;

package body Coordinate_Transform is

   package EF renames Ada.Numerics.Long_Elementary_Functions;

   ----------------------------------------------------------------
   function Geodetic_To_ECEF (Pos : Geodetic_Position) return ECEF_Position is
      Sin_Lat : constant Long_Float := EF.Sin (Long_Float (Pos.Latitude));
      Cos_Lat : constant Long_Float := EF.Cos (Long_Float (Pos.Latitude));
      Sin_Lon : constant Long_Float := EF.Sin (Long_Float (Pos.Longitude));
      Cos_Lon : constant Long_Float := EF.Cos (Long_Float (Pos.Longitude));

      N : constant Long_Float :=
        WGS84_A / EF.Sqrt (1.0 - WGS84_E2 * Sin_Lat * Sin_Lat);
      Alt : constant Long_Float := Long_Float (Pos.Altitude);
   begin
      return (X => Meters ((N + Alt) * Cos_Lat * Cos_Lon),
              Y => Meters ((N + Alt) * Cos_Lat * Sin_Lon),
              Z => Meters ((N * (1.0 - WGS84_E2) + Alt) * Sin_Lat));
   end Geodetic_To_ECEF;

   ----------------------------------------------------------------
   function ECEF_To_ENU
     (Pos : ECEF_Position;
      Ref : Geodetic_Position) return ENU_Position
   is
      Ref_ECEF : constant ECEF_Position := Geodetic_To_ECEF (Ref);

      Dx : constant Long_Float := Long_Float (Pos.X) - Long_Float (Ref_ECEF.X);
      Dy : constant Long_Float := Long_Float (Pos.Y) - Long_Float (Ref_ECEF.Y);
      Dz : constant Long_Float := Long_Float (Pos.Z) - Long_Float (Ref_ECEF.Z);

      Sin_Lat : constant Long_Float := EF.Sin (Long_Float (Ref.Latitude));
      Cos_Lat : constant Long_Float := EF.Cos (Long_Float (Ref.Latitude));
      Sin_Lon : constant Long_Float := EF.Sin (Long_Float (Ref.Longitude));
      Cos_Lon : constant Long_Float := EF.Cos (Long_Float (Ref.Longitude));

      E : constant Long_Float := -Sin_Lon * Dx + Cos_Lon * Dy;
      N : constant Long_Float :=
        -Sin_Lat * Cos_Lon * Dx - Sin_Lat * Sin_Lon * Dy + Cos_Lat * Dz;
      U : constant Long_Float :=
        Cos_Lat * Cos_Lon * Dx + Cos_Lat * Sin_Lon * Dy + Sin_Lat * Dz;
   begin
      return (East  => Meters (E),
              North => Meters (N),
              Up    => Meters (U));
   end ECEF_To_ENU;

   ----------------------------------------------------------------
   function Geodetic_To_ENU
     (Pos : Geodetic_Position;
      Ref : Geodetic_Position) return ENU_Position
   is
   begin
      return ECEF_To_ENU (Geodetic_To_ECEF (Pos), Ref);
   end Geodetic_To_ENU;

end Coordinate_Transform;
