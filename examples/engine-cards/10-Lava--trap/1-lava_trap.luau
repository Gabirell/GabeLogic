-- Patch: Lava / trap
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function start(self)
    -- On start [1]
    -- Set number [2]
    gabe.set("lives", 3)
    -- Show text on screen [3]
    gabe.show_text("Lives: {lives}", 0, "top", self.id)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near [4]
    local n4 = gabe.distance(self, "#2" --[[Player]]) <= 0.1
    if n4 and not self._n4 then
        -- Play sound [7]
        gabe.sound("hit", 1)
        -- Add to number [5]
        gabe.add("lives", -1)
        -- Put at [6]
        gabe.put_at("#2" --[[Player]], "#3" --[[Lamp]])
    elseif self._n4 and not n4 then
    end
    self._n4 = n4

    -- Number falls to [8]
    local f8 = gabe.get("lives") <= 0
    if f8 and self._f8 == false then
        -- Show text on screen [9]
        gabe.show_text("Game over", 0, "middle", self.id)
        -- Wait [10]
        gabe.after(self, 3, function()
            -- Start again [11]
            gabe.restart()
        end)
    end
    self._f8 = f8
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 on_start 0 0
@2 set_number 250 0
@3 show_text 500 0
@4 gets_near 0 110
@5 add_number 250 123
@6 put_at 500 145
@7 play_sound 750 110
@8 number_falls 0 220
@9 show_text 250 246
@10 wait 500 268
@11 restart 750 233
]]