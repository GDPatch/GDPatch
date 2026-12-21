using System.Reflection;
using System.Runtime.Loader;

// ReSharper disable ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract the types are wrong lol

namespace GDPatchSharp.Loader;

internal class ModLoadContext(
    string path,
    AssemblyLoadContext thisLoadContext,
    AssemblyLoadContext? gameLoadContext
) : AssemblyLoadContext(isCollectible: false) {
    private readonly AssemblyDependencyResolver resolver = new(path);

    protected override Assembly Load(AssemblyName assemblyName) {
        try {
            // Load game assemblies (like GodotSharp) first.
            var assemblyFromGameContext = gameLoadContext?.LoadFromAssemblyName(assemblyName);
            if (assemblyFromGameContext is not null) return assemblyFromGameContext;
        } catch {
            // ignored
        }

        try {
            // Load our assemblies (like GDPatchSharp) next.
            var assemblyFromThisContext = thisLoadContext.LoadFromAssemblyName(assemblyName);
            if (assemblyFromThisContext is not null) return assemblyFromThisContext;
        } catch {
            // ignored
        }

        // Load assemblies from the mod itself.
        var assemblyPath = this.resolver.ResolveAssemblyToPath(assemblyName);
        if (assemblyPath is null) return null!;

        return this.LoadFromAssemblyPath(assemblyPath);
    }

    protected override nint LoadUnmanagedDll(string unmanagedDllName) {
        var libraryPath = this.resolver.ResolveUnmanagedDllToPath(unmanagedDllName);
        return libraryPath is not null
            ? this.LoadUnmanagedDllFromPath(libraryPath)
            : 0;
    }
}
