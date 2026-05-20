-----------------------------------------------------------------------
--  Logger -- Minimal logging abstraction for subsystem diagnostics.
--
--  Severity levels follow MIL-STD-1553 / common defense conventions.
-----------------------------------------------------------------------

package Logger is

   type Severity is (Debug, Info, Warning, Error, Critical);

   procedure Log
     (Level   : in Severity;
      Module  : in String;
      Message : in String);
   --  Write a timestamped log entry to standard output.

   procedure Set_Level (Level : in Severity);
   --  Messages below this level are suppressed.

   function Current_Level return Severity;

end Logger;
