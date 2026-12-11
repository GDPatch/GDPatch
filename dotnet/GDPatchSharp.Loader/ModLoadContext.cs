using System.Reflection;
using System.Runtime.Loader;

namespace GDPatchSharp.Loader;

internal class ModLoadContext : AssemblyLoadContext {
    private readonly AssemblyDependencyResolver resolver;
    private readonly AssemblyLoadContext defaultLoadContext;

    public ModLoadContext(string path, AssemblyLoadContext defaultLoadContext) : base(isCollectible: false) {
        this.resolver = new AssemblyDependencyResolver(path);
        this.defaultLoadContext = defaultLoadContext;
    }

    protected override Assembly Load(AssemblyName assemblyName) {
        var gdpatchAssembly = typeof(IGDPatch).Assembly;

        try {
            var defaultAssembly = this.defaultLoadContext.LoadFromAssemblyName(assemblyName);
            // ReSharper disable once ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
            if (defaultAssembly is not null) return defaultAssembly;
        } catch {
            // ignored
        }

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
