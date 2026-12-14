import gdb, time
gdb.execute("set debuginfod enabled off")
gdb.execute("set pagination off")
gdb.execute("set print thread-events off")
gdb.execute("handle SIGUSR1 stop print nopass")
gdb.execute("handle SIGPIPE nostop noprint pass")
out = open("/home/alberto/.cache/lintra-u-perf-02/out/stacks/samples.txt", "w")
t0 = time.time()
gdb.execute("run")
i = 0
while True:
    try:
        text = gdb.execute("thread apply all bt 80", to_string=True)
    except gdb.error:
        break
    out.write("=== %d %.2f\n" % (i, time.time() - t0)); out.write(text); i += 1
    try:
        gdb.execute("continue")
    except gdb.error:
        break
out.close()
