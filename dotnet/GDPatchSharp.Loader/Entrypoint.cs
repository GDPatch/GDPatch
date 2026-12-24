using System.Reflection;
using System.Runtime.Loader;

namespace GDPatchSharp.Loader;

internal class Entrypoint {
    internal unsafe delegate void MainDelegate(GDPatchDotnetInterface* interfacePtr);

    internal static GDPatchDotnetInterface? Interface = null;

    internal static unsafe void Main(GDPatchDotnetInterface* interfacePtr) {
        Interface = *interfacePtr;

        // Retreive the game's AssemblyLoadContext by checking for an existing GodotSharp instance.
        var thisContext = AssemblyLoadContext.GetLoadContext(Assembly.GetExecutingAssembly())
                          ?? AssemblyLoadContext.Default;
        AssemblyLoadContext? gameContext = null;

        foreach (var alc in AssemblyLoadContext.All) {
            foreach (var assembly in alc.Assemblies) {
                if (assembly.GetName().Name == "GodotSharp") {
                    gameContext = alc;
                    break;
                }
            }

            if (gameContext is not null) break;
        }

        try {
            var gdpatch = new GDPatch();

            foreach (var mod in gdpatch.GetMods()) {
                if (mod.DotnetAssembly is { } assembly) {
                    var modDir = gdpatch.GetModDirectory(mod.Id);
                    if (modDir is null) continue;

                    var assemblyPath = Path.Combine(modDir, "dotnet", assembly);
                    assemblyPath = Path.GetFullPath(assemblyPath);

                    if (!File.Exists(assemblyPath)) {
                        Console.WriteLine($"Assembly for mod {mod.Id} does not exist: " + assemblyPath);
                        continue;
                    }

                    try {
                        var modContext = new ModLoadContext(assemblyPath, thisContext, gameContext);
                        LoadMod(gdpatch, mod, assemblyPath, modContext);
                    } catch (Exception e) {
                        Console.WriteLine(e);
                    }
                }
            }
        } catch (Exception e) {
            Console.WriteLine(e);
        }
    }

    private static (Assembly Assembly, IGDPatchMod ModInstance)? LoadMod(
        GDPatch gdpatch,
        ModInfo modInfo,
        string assemblyPath,
        AssemblyLoadContext assemblyLoadContext
    ) {
        var assembly = assemblyLoadContext.LoadFromAssemblyPath(assemblyPath);

        var modType = assembly.GetTypes().FirstOrDefault(t =>
            t.GetInterfaces().FirstOrDefault(i => i.FullName == typeof(IGDPatchMod).FullName) != null);

        if (modType is null) {
            Console.WriteLine($"Assembly at {assemblyPath} does not contain a mod");
            return null;
        }

        var scopedGdpatch = new ScopedGDPatch(gdpatch, modInfo);
        var ctor = modType.GetConstructor([typeof(IGDPatch)]);

        var instance = ctor is not null
            ? ctor.Invoke([scopedGdpatch]) as IGDPatchMod
            : Activator.CreateInstance(modType) as IGDPatchMod;

        if (instance is null) {
            Console.WriteLine($"Mod type {modType} didn't construct correctly");
            return null;
        }

        return (assembly, instance);
    }
}
