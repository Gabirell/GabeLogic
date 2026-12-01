-- Patch: Traffic light
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Once, after [1]
    if not self._af1 and gabe.time() >= 0.5 then
        self._af1 = true
        -- Again and again [2]
        for i2 = 0, 100 - 1 do
            gabe.after(self, i2 * 3, function()
                -- One after another [3]
                do
                    -- Set colour [4]
                    gabe.set_prop(("#" .. self.id), "colour", ({ r = 1, g = 0.15, b = 0.1 }).r, ({ r = 1, g = 0.15, b = 0.1 }).g, ({ r = 1, g = 0.15, b = 0.1 }).b)
                end
                gabe.after(self, 1, function()
                    -- Set colour [5]
                    gabe.set_prop(("#" .. self.id), "colour", ({ r = 1, g = 0.65, b = 0 }).r, ({ r = 1, g = 0.65, b = 0 }).g, ({ r = 1, g = 0.65, b = 0 }).b)
                    gabe.after(self, 1, function()
                        -- Set colour [6]
                        gabe.set_prop(("#" .. self.id), "colour", ({ r = 0.1, g = 0.9, b = 0.3 }).r, ({ r = 0.1, g = 0.9, b = 0.3 }).g, ({ r = 0.1, g = 0.9, b = 0.3 }).b)
                    end)
                end)
            end)
        end
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 after_seconds 0 40
@2 again_and_again 260 40
@3 sequence 520 40 {"icon":"🚦"}
@4 set_colour 800 -60
@5 set_colour 800 120
@6 set_colour 800 300
]]