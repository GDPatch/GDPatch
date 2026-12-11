using System.Reflection;
using System.Runtime.Loader;

namespace GDPatchSharp.Loader;

internal class Entrypoint {
    internal unsafe delegate void MainDelegate(GDPatchDotnetInterface* iface);

    internal static GDPatchDotnetInterface? Interface = null;

    internal static unsafe void Main(GDPatchDotnetInterface* iface) {
        try {
            Interface = *iface;
            var gdpatch = new GDPatch();

            foreach (var mod in gdpatch.GetMods()) {
                // Console.WriteLine("mod " + mod.Id);
                if (mod.DotnetAssembly is { } assembly) {
                    var modDir = gdpatch.GetModDirectory(mod.Id);
                    if (modDir is null) continue;

                    var assemblyPath = Path.Combine(modDir, "dotnet", assembly);
                    assemblyPath = Path.GetFullPath(assemblyPath);
                    if (!File.Exists(assemblyPath)) {
                        Console.WriteLine($"Assembly for mod {mod.Id} does not exist: " + assemblyPath);
                        continue;
                    }

                    LoadMod(gdpatch, mod, assemblyPath);
                }
            }
        } catch (Exception e) {
            Console.WriteLine(e);
        }
    }

    private static IGDPatchMod? LoadMod(GDPatch gdpatch, ModInfo modInfo, string assemblyPath) {
        var fullAssemblyPath = Path.GetFullPath(assemblyPath);

        var defaultLoadContext = AssemblyLoadContext.GetLoadContext(Assembly.GetExecutingAssembly()) ?? AssemblyLoadContext.Default;
        var context = new ModLoadContext(fullAssemblyPath, defaultLoadContext);
        var assembly = context.LoadFromAssemblyPath(fullAssemblyPath);
        var modType = assembly.GetTypes().FirstOrDefault(t =>
            t.GetInterfaces().FirstOrDefault(i => i.FullName == typeof(IGDPatchMod).FullName) != null);

        if (modType == null) {
            Console.WriteLine($"Assembly at {assemblyPath} does not contain a mod");
            return null;
        }

        var scopedGdpatch = new ScopedGDPatch(gdpatch, modInfo);
        var ctor = modType.GetConstructor([typeof(IGDPatch)]);

        return ctor is not null
            ? ctor.Invoke([scopedGdpatch]) as IGDPatchMod
            : Activator.CreateInstance(modType) as IGDPatchMod;
    }
}
