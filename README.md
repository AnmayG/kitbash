```
       ooooo
      oooo
     ooo
     ++      +------
     ||      |+-+ |      __ _______________  ___   ______ __
   /---------|| | |     / //_/  _/_  __/ _ )/ _ | / __/ // /
  + ========  +-+ |    / ,< _/ /  / / / _  / __ |_\ \/ _  /
  _|--O========O~\\-+ /_/|_/___/ /_/ /____/_/ |_/___/_//_/
 //// \\_/      \\_/  \_/ \_/    \_/\_/    \_/\_/  \_/\_/
```

# Kitbash

Kitbash is the only MCP gateway which actually improves the MCP servers you use.

It works by generating Typescript CLIs which are each run inside a Deno sandbox.
Your LLM then writes commands which interact with these CLIs dynamically.
This allows the LLM to dynamically decide whether to pull in documentation about a tool only when it needs to.

This is inspired by Apple's CodeAct paper and Cloudflare's Codemode.
