{:ok, pid} = Noka.Server.start()
Process.monitor(pid)
receive do
  {:DOWN, _, _, _, reason} -> exit(reason)
end
