-----------------------------------------------------------------------
--  Kalman_Filter -- Simplified 2-D constant-velocity Kalman filter
--                   for track smoothing and prediction.
--
--  State vector:  [x, y, vx, vy]  (4 elements)
--  Measurement:   [x, y]          (2 elements)
--
--  This is a textbook alpha-beta filter with fixed process noise and
--  measurement noise tuning.  Defense-grade systems would use a
--  6-DOF Extended Kalman Filter with IMM, but this captures the
--  essential migration surface: matrix math, fixed arrays, and
--  in-out parameter passing.
-----------------------------------------------------------------------

with Track_Types;  use Track_Types;

package Kalman_Filter is

   State_Dim : constant := 4;
   Meas_Dim  : constant := 2;

   type State_Vector is array (1 .. State_Dim) of Long_Float;
   type Covariance   is array (1 .. State_Dim, 1 .. State_Dim) of Long_Float;
   type Meas_Vector  is array (1 .. Meas_Dim)  of Long_Float;

   type Filter_State is record
      X : State_Vector := (others => 0.0);
      P : Covariance   := (others => (others => 0.0));
   end record;

   procedure Initialize
     (F     : out Filter_State;
      X_Init : in Meters;
      Y_Init : in Meters;
      Vx_Init : in Meters_Per_Second;
      Vy_Init : in Meters_Per_Second);
   --  Set the initial state and default covariance.

   procedure Predict
     (F  : in out Filter_State;
      Dt : in     Seconds);
   --  Propagate state forward by Dt seconds.

   procedure Update
     (F    : in out Filter_State;
      Meas : in     Meas_Vector);
   --  Incorporate a position measurement [x, y].

   function Position_X (F : Filter_State) return Meters;
   function Position_Y (F : Filter_State) return Meters;
   function Velocity_X (F : Filter_State) return Meters_Per_Second;
   function Velocity_Y (F : Filter_State) return Meters_Per_Second;

end Kalman_Filter;
