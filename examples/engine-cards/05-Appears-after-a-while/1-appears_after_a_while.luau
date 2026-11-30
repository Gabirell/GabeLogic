-- Patch: Appears after a while
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function start(self)
    -- On start [1]
    -- Show or hide [2]
    gabe.set_visible("#1" --[[Appears after a while]], false)
    -- Wait [3]
    gabe.after(self, 3, function()
        -- Show or hide [4]
        gabe.set_visible("#1" --[[Appears after a while]], true)
    end)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 on_start 0 0
@2 show_thing 250 0
@3 wait 500 0
@4 show_thing 750 0
]]