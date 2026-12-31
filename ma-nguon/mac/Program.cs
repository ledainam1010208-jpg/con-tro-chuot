using System;
using System.IO;

namespace MeoConTro
{
    static class Program
    {
        static int Main(string[] args)
        {
            if (args.Length == 2 && args[0] == "--ve-thu") { CoreDump.Write(args[1]); return 0; }
            if (!OperatingSystem.IsMacOS()) { Console.Error.WriteLine("Bản này chỉ chạy trên macOS."); return 1; }
            try { MacApp.Run(Array.IndexOf(args, "--an") < 0); return 0; }
            catch (Exception e) { MacApp.Log(e.ToString()); Console.Error.WriteLine(e); return 1; }
        }
    }
}
