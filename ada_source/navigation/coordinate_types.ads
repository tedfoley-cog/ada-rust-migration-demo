-----------------------------------------------------------------------
--  Coordinate_Types -- Geodetic, ECEF, and local ENU type definitions
--
--  Reference: NGA.STND.0036_1.0.0_WGS84 (World Geodetic System 1984)
--  All angles are in radians; all distances in meters.
-----------------------------------------------------------------------

with Track_Types;  use Track_Types;

package Coordinate_Types is

   --  WGS-84 ellipsoid constants.
   WGS84_A : constant Long_Float := 6_378_137.0;
   --  Semi-major axis (meters).

   WGS84_F : constant Long_Float := 1.0 / 298.257_223_563;
   --  Flattening.

   WGS84_E2 : constant Long_Float :=
     2.0 * WGS84_F - WGS84_F * WGS84_F;
   --  First eccentricity squared.

   --  ── Coordinate frames ─────────────────────────────────────────

   type Geodetic_Position is record
      Latitude  : Radians := 0.0;   --  phi
      Longitude : Radians := 0.0;   --  lambda
      Altitude  : Meters  := 0.0;   --  height above ellipsoid
   end record;

   type ECEF_Position is record
      X : Meters := 0.0;
      Y : Meters := 0.0;
      Z : Meters := 0.0;
   end record;

   type ENU_Position is record
      East  : Meters := 0.0;
      North : Meters := 0.0;
      Up    : Meters := 0.0;
   end record;

end Coordinate_Types;
