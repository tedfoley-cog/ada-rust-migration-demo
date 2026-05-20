-----------------------------------------------------------------------
--  Coordinate_Transform -- WGS-84 geodetic <-> ECEF <-> local ENU
--
--  Implements the standard geodetic-to-ECEF and ECEF-to-ENU
--  transformations per NGA.STND.0036_1.0.0_WGS84.
-----------------------------------------------------------------------

with Coordinate_Types;  use Coordinate_Types;

package Coordinate_Transform is

   function Geodetic_To_ECEF (Pos : Geodetic_Position) return ECEF_Position;
   --  Convert geodetic (lat, lon, alt) to Earth-Centered Earth-Fixed.

   function ECEF_To_ENU
     (Pos : ECEF_Position;
      Ref : Geodetic_Position) return ENU_Position;
   --  Convert ECEF to local East-North-Up relative to a reference
   --  point (typically the sensor or command post location).

   function Geodetic_To_ENU
     (Pos : Geodetic_Position;
      Ref : Geodetic_Position) return ENU_Position;
   --  Convenience: geodetic directly to local ENU.

end Coordinate_Transform;
