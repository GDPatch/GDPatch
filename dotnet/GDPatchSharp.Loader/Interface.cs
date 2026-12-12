using System.Runtime.InteropServices;
using System.Text;

namespace GDPatchSharp.Loader;

[StructLayout(LayoutKind.Sequential)]
public unsafe struct GDPatchDotnetInterface {
    public delegate* unmanaged<GDPatchDotnetString*, GDPatchDotnetString*> ProcessIpc;
    public delegate* unmanaged<byte*, ulong, GDPatchDotnetString*> CreateString;
    public delegate* unmanaged<GDPatchDotnetString*, void> FreeString;
}

// this class kinda sucks... blegh
[StructLayout(LayoutKind.Sequential)]
public unsafe struct GDPatchDotnetString : IDisposable {
    public byte* Pointer;
    public ulong Length;

    public static GDPatchDotnetString* Create(string str) {
        var bytes = Encoding.UTF8.GetBytes(str);
        fixed (byte* ptr = bytes) {
            return Entrypoint.Interface!.Value.CreateString(ptr, (ulong) bytes.Length);
        }
    }

    public override string ToString() {
        var span = new Span<byte>(this.Pointer, (int) this.Length);
        return Encoding.UTF8.GetString(span);
    }

    public void Dispose() {
        this.Free();
    }

    public void Free() {
        fixed (GDPatchDotnetString* ptr = &this) {
            Entrypoint.Interface!.Value.FreeString(ptr);
        }
    }
}
