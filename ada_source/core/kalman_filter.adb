-----------------------------------------------------------------------
--  Kalman_Filter -- Body
--
--  Implements a 4-state constant-velocity Kalman filter.
--  All matrix operations are unrolled for the fixed 4x4 / 2x4
--  dimensions (no generic linear-algebra library dependency).
-----------------------------------------------------------------------

package body Kalman_Filter is

   --  Tuning constants (fixed for this subsystem).
   Process_Noise : constant Long_Float := 1.0;
   Meas_Noise    : constant Long_Float := 10.0;

   --  ── Helpers ──────────────────────────────────────────────────

   procedure Set_Identity (M : out Covariance) is
   begin
      M := (others => (others => 0.0));
      for I in 1 .. State_Dim loop
         M (I, I) := 1.0;
      end loop;
   end Set_Identity;

   --  ── Public API ───────────────────────────────────────────────

   procedure Initialize
     (F       : out Filter_State;
      X_Init  : in  Meters;
      Y_Init  : in  Meters;
      Vx_Init : in  Meters_Per_Second;
      Vy_Init : in  Meters_Per_Second)
   is
   begin
      F.X := (1 => Long_Float (X_Init),
              2 => Long_Float (Y_Init),
              3 => Long_Float (Vx_Init),
              4 => Long_Float (Vy_Init));
      Set_Identity (F.P);
      --  Scale initial covariance.
      F.P (1, 1) := 100.0;
      F.P (2, 2) := 100.0;
      F.P (3, 3) := 10.0;
      F.P (4, 4) := 10.0;
   end Initialize;

   ----------------------------------------------------------------
   procedure Predict
     (F  : in out Filter_State;
      Dt : in     Seconds)
   is
      D : constant Long_Float := Long_Float (Dt);
   begin
      --  State prediction: x' = F * x
      --    x = x + vx * dt
      --    y = y + vy * dt
      F.X (1) := F.X (1) + F.X (3) * D;
      F.X (2) := F.X (2) + F.X (4) * D;

      --  Covariance prediction (simplified — add process noise to
      --  diagonal only; full F*P*F' omitted for clarity).
      for I in 1 .. State_Dim loop
         F.P (I, I) := F.P (I, I) + Process_Noise * D;
      end loop;
   end Predict;

   ----------------------------------------------------------------
   procedure Update
     (F    : in out Filter_State;
      Meas : in     Meas_Vector)
   is
      --  Innovation: y = z - H*x  (H extracts positions)
      Y1 : constant Long_Float := Meas (1) - F.X (1);
      Y2 : constant Long_Float := Meas (2) - F.X (2);

      --  Innovation covariance: S = H*P*H' + R
      S11 : constant Long_Float := F.P (1, 1) + Meas_Noise;
      S22 : constant Long_Float := F.P (2, 2) + Meas_Noise;

      --  Kalman gain (diagonal approximation for 2x2 S):
      --    K = P * H' * inv(S)
      K1 : constant Long_Float := F.P (1, 1) / S11;
      K2 : constant Long_Float := F.P (2, 2) / S22;
      K3 : constant Long_Float := F.P (3, 1) / S11;
      K4 : constant Long_Float := F.P (4, 2) / S22;
   begin
      --  State update: x = x + K * y
      F.X (1) := F.X (1) + K1 * Y1;
      F.X (2) := F.X (2) + K2 * Y2;
      F.X (3) := F.X (3) + K3 * Y1;
      F.X (4) := F.X (4) + K4 * Y2;

      --  Covariance update: P = (I - K*H) * P  (simplified)
      F.P (1, 1) := (1.0 - K1) * F.P (1, 1);
      F.P (2, 2) := (1.0 - K2) * F.P (2, 2);
      F.P (3, 1) := (1.0 - K3) * F.P (3, 1);
      F.P (4, 2) := (1.0 - K4) * F.P (4, 2);
   end Update;

   ----------------------------------------------------------------
   function Position_X (F : Filter_State) return Meters is
   begin
      return Meters (F.X (1));
   end Position_X;

   function Position_Y (F : Filter_State) return Meters is
   begin
      return Meters (F.X (2));
   end Position_Y;

   function Velocity_X (F : Filter_State) return Meters_Per_Second is
   begin
      return Meters_Per_Second (F.X (3));
   end Velocity_X;

   function Velocity_Y (F : Filter_State) return Meters_Per_Second is
   begin
      return Meters_Per_Second (F.X (4));
   end Velocity_Y;

end Kalman_Filter;
