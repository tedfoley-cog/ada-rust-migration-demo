-----------------------------------------------------------------------
--  Track_Correlator -- Sensor-to-track association engine.
--
--  Uses a nearest-neighbour gate (distance + velocity residual) to
--  decide whether an incoming sensor report correlates with an
--  existing track.  If no gate is satisfied, the report seeds a new
--  tentative track.
-----------------------------------------------------------------------

with Track_Types;  use Track_Types;

package Track_Correlator is

   --  Correlation gate thresholds.
   Position_Gate : constant Meters           := 500.0;
   Velocity_Gate : constant Meters_Per_Second := 50.0;

   type Correlation_Result is (Correlated, New_Track, Gate_Failed);

   procedure Correlate
     (Report : in  Track_Record;
      Result : out Correlation_Result;
      Slot   : out Track_Index);
   --  Attempt to correlate Report against all active tracks.
   --  If Correlated, Slot is the matched track.
   --  If New_Track, Slot is the newly inserted track.
   --  If Gate_Failed, the store was full — Slot is undefined.

   function Distance (A, B : Kinematic_State) return Long_Float;
   --  Euclidean distance in 3-D position space.

   function Velocity_Residual (A, B : Kinematic_State) return Long_Float;
   --  Magnitude of the velocity difference vector.

end Track_Correlator;
