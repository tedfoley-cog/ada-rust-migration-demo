-----------------------------------------------------------------------
--  Logger -- Body
-----------------------------------------------------------------------

with Ada.Text_IO;

package body Logger is

   Min_Level : Severity := Info;

   ----------------------------------------------------------------
   procedure Log
     (Level   : in Severity;
      Module  : in String;
      Message : in String)
   is
   begin
      if Level >= Min_Level then
         Ada.Text_IO.Put_Line
           ("[" & Severity'Image (Level) & "] " &
            Module & ": " & Message);
      end if;
   end Log;

   ----------------------------------------------------------------
   procedure Set_Level (Level : in Severity) is
   begin
      Min_Level := Level;
   end Set_Level;

   ----------------------------------------------------------------
   function Current_Level return Severity is
   begin
      return Min_Level;
   end Current_Level;

end Logger;
