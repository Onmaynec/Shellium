-- Optional Clink completion adapter. No shell execution or history access.
if not clink or not clink.argmatcher then return end
local function catalog()
    return clink.argmatcher():addarg({"add", "list", "show", "remove"}):addflags("--json", "--help")
end
local function theme()
    return clink.argmatcher():addarg({"list","validate","import","export","apply","reset","show","new","capabilities","resolve","preview"})
end
local function register(name)
    clink.argmatcher(name):addflags("--help","--version","--config","--profile"):addarg({
        "bridge"..clink.argmatcher():addarg({"plan","run"}),
        "plugin"..clink.argmatcher():addarg({"validate","list","show","install","enable","disable","remove","import-theme","apply-presentation"}),
        "health"..clink.argmatcher():addflags("--json"),
        "palette",
        "monitor"..clink.argmatcher():addflags("--once","--color"),
        "route"..clink.argmatcher():addarg({"inspect"}),
        "visual"..clink.argmatcher():addarg({"show","set","reset"}),
        "studio"..clink.argmatcher():addflags("--classic","--color","--help"),
        "bookmark"..catalog(),
        "favorite"..catalog(),
        "alias"..catalog(),
        "theme"..theme(),
        "profile"..clink.argmatcher():addarg({"list","create","show","switch"}),
        "context"..clink.argmatcher():addarg({"inspect","tools","git","profile"}),
        "system"..clink.argmatcher():addflags("--cpu","--json"),
        "terminal"..clink.argmatcher():addarg({"list","detect","show","validate","new","preview","export","install","status","backup","remove"}),
        "startup"..clink.argmatcher():addarg({"list","preview","new","validate","enable","status","render","welcome","disable"}),
        "doctor"..clink.argmatcher():addflags("--json"),
        "config"..clink.argmatcher():addarg({"validate"}),
        "cmd"..clink.argmatcher():addarg({"status"})
    })
end
register("shellium")
register("shellium.exe")
