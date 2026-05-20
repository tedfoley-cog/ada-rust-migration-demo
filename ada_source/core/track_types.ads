-----------------------------------------------------------------------
--  Track_Types -- Core type definitions for the Track Management
--                 Subsystem.  All track records, enumerations, and
--                 constants used across the system are declared here.
--
--  Ada 95 compatible.  No tagged types or controlled types are used
--  to keep the migration surface straightforward.
-----------------------------------------------------------------------

package Track_Types is

   --  ── Identification ────────────────────────────────────────────

   type Track_ID is range 0 .. 65_535;
   --  Unique numeric identifier assigned by the track store.
   --  Zero is reserved as "no track".

   Null_Track : constant Track_ID := 0;

   subtype Sensor_ID is Positive range 1 .. 256;
   --  Each contributing sensor is numbered 1..256.

   --  ── Classification ────────────────────────────────────────────

   type IFF_Code is (Pending, Hostile, Friendly, Neutral, Unknown);
   --  Identification-Friend-or-Foe result.  "Pending" means the IFF
   --  interrogation has not completed yet.

   type Threat_Level is (None, Low, Medium, High, Critical);
   --  Tactical threat assessment based on kinematics, IFF, and weapon
   --  envelope analysis.

   type Track_Quality is range 0 .. 100;
   --  Percentage confidence in the track solution.  Values below 30
   --  are considered "tentative"; below 10 triggers track drop.

   Drop_Threshold : constant Track_Quality := 10;

   --  ── Kinematics ────────────────────────────────────────────────

   type Meters    is new Long_Float;
   type Meters_Per_Second is new Long_Float;
   type Radians   is new Long_Float;
   type Seconds   is new Long_Float;

   type Kinematic_State is record
      X   : Meters           := 0.0;   --  East    (ENU)
      Y   : Meters           := 0.0;   --  North   (ENU)
      Z   : Meters           := 0.0;   --  Up      (ENU)
      Vx  : Meters_Per_Second := 0.0;  --  East velocity
      Vy  : Meters_Per_Second := 0.0;  --  North velocity
      Vz  : Meters_Per_Second := 0.0;  --  Up velocity
   end record;

   --  ── Track Record ──────────────────────────────────────────────

   type Track_Record is record
      ID          : Track_ID       := Null_Track;
      Source      : Sensor_ID      := 1;
      Identity    : IFF_Code       := Pending;
      Threat      : Threat_Level   := None;
      Quality     : Track_Quality  := 0;
      State       : Kinematic_State;
      Last_Update : Seconds        := 0.0;
   end record;

   --  ── Array Types ───────────────────────────────────────────────

   Max_Tracks : constant := 1024;
   type Track_Index is range 1 .. Max_Tracks;
   type Track_Array is array (Track_Index) of Track_Record;

end Track_Types;
